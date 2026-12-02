use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
};

use cap_std::{ambient_authority, fs::Dir};
use freya::prelude::*;

use crate::{
    theme::{self, Palette},
    workspace::{Source, Workspace},
};

pub const DEMOS: &[&str] = &[
    "Studio notebook",
    "Physics",
    "Research with a deliberately long filename.pdf",
];

#[derive(Clone)]
struct Entry {
    path: PathBuf,
    directory: bool,
}

fn list(root: &Path, path: &Path) -> io::Result<Vec<Entry>> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| io::Error::other("Folder is outside the workspace"))?;
    let directory = Dir::open_ambient_dir(root, ambient_authority())?;
    let mut checked = PathBuf::new();
    for component in relative.components() {
        let std::path::Component::Normal(name) = component else {
            return Err(io::Error::other("Invalid workspace path"));
        };
        checked.push(name);
        if directory.symlink_metadata(&checked)?.is_symlink() {
            return Err(io::Error::other("Symbolic links are skipped"));
        }
    }
    let mut entries = Vec::new();
    let relative = if relative.as_os_str().is_empty() {
        Path::new(".")
    } else {
        relative
    };
    for child in directory.read_dir(relative)? {
        let child = child?;
        let kind = child.file_type()?;
        if kind.is_dir() || kind.is_file() {
            entries.push(Entry {
                path: path.join(child.file_name()),
                directory: kind.is_dir(),
            });
        }
    }
    entries.sort_by(|left, right| {
        right
            .directory
            .cmp(&left.directory)
            .then_with(|| left.path.cmp(&right.path))
    });
    Ok(entries)
}

enum Folder {
    Loading(u64),
    Ready(Vec<Entry>),
    Error(String),
}

#[derive(Default)]
struct Tree {
    open: BTreeMap<PathBuf, Folder>,
    request: u64,
}

impl Tree {
    fn toggle(&mut self, path: &Path) -> Option<u64> {
        if self.open.remove(path).is_some() {
            self.open.retain(|child, _| !child.starts_with(path));
            None
        } else {
            self.request += 1;
            self.open
                .insert(path.to_owned(), Folder::Loading(self.request));
            Some(self.request)
        }
    }
}

fn toggle(mut state: State<Tree>, root: PathBuf, path: PathBuf) {
    let Some(request) = state.write().toggle(&path) else {
        return;
    };

    let (send, receive) = futures_channel::oneshot::channel();
    let requested = path.clone();
    std::thread::spawn(move || {
        let _ = send.send(list(&root, &requested));
    });
    spawn(async move {
        let result = receive.await;
        if let Some(slot) = state.write().open.get_mut(&path)
            && matches!(slot, Folder::Loading(id) if *id == request)
        {
            *slot = match result {
                Ok(Ok(entries)) => Folder::Ready(entries),
                Ok(Err(error)) => Folder::Error(error.to_string()),
                Err(_) => Folder::Error("Folder listing unavailable".into()),
            };
        }
    });
}

#[derive(PartialEq)]
pub struct Explorer {
    pub root: Option<PathBuf>,
    pub model: State<Workspace>,
    pub palette: Palette,
}

impl Component for Explorer {
    fn render(&self) -> impl IntoElement {
        let tree = use_state(Tree::default);
        use_side_effect_with_deps(&self.root, move |root| {
            if let Some(path) = root {
                toggle(tree, path.clone(), path.clone());
            }
        });
        let demo_open = use_state(|| true);
        let current = self.model.read();
        let active = current
            .active()
            .and_then(|view| current.document(view))
            .map(|doc| &doc.source);
        let rows = Rows {
            tree,
            model: self.model,
            active,
            palette: self.palette,
        };
        let mut children = Vec::new();
        if let Some(root) = &self.root {
            let snapshot = tree.read();
            rows.folder(&snapshot, root, root, 0, &mut children);
        } else {
            let mut expanded = demo_open;
            children.push(
                Row {
                    title: "Demo documents".into(),
                    icon: if demo_open() { "▾ ▰" } else { "▸ ▰" },
                    depth: 0,
                    selected: false,
                    palette: self.palette,
                    action: Callback::new(move |()| expanded.toggle()),
                }
                .into_element(),
            );
            if demo_open() {
                children.extend(
                    DEMOS
                        .iter()
                        .map(|title| rows.file(Source::Demo((*title).into()), 1)),
                );
            }
        }
        rect()
            .expanded()
            .background(self.palette.panel)
            .child(
                rect()
                    .height(Size::px(theme::TAB))
                    .padding(Gaps::new_all(theme::INSET))
                    .color(self.palette.muted)
                    .font_size(theme::SMALL)
                    .child("EXPLORER"),
            )
            .child(ScrollView::new().expanded().children(children))
    }
}

struct Rows<'a> {
    tree: State<Tree>,
    model: State<Workspace>,
    active: Option<&'a Source>,
    palette: Palette,
}

impl Rows<'_> {
    fn folder(
        &self,
        snapshot: &Tree,
        root: &Path,
        path: &Path,
        depth: usize,
        rows: &mut Vec<Element>,
    ) {
        let node = snapshot.open.get(path);
        let folder = path.to_owned();
        let selected_root = root.to_owned();
        let tree = self.tree;
        rows.push(
            Row {
                title: Source::File(path.to_owned()).title(),
                icon: if node.is_some() { "▾ ▰" } else { "▸ ▰" },
                depth,
                selected: false,
                palette: self.palette,
                action: Callback::new(move |()| {
                    toggle(tree, selected_root.clone(), folder.clone())
                }),
            }
            .into_element(),
        );

        match node {
            Some(Folder::Ready(entries)) if !entries.is_empty() => {
                for entry in entries {
                    if entry.directory {
                        self.folder(snapshot, root, &entry.path, depth + 1, rows);
                    } else {
                        rows.push(self.file(Source::File(entry.path.clone()), depth + 1));
                    }
                }
            }
            Some(node) => {
                let message = match node {
                    Folder::Ready(_) => "Empty folder",
                    Folder::Loading(_) => "Loading…",
                    Folder::Error(message) => message,
                };
                rows.push(
                    rect()
                        .padding(Gaps::new_all(theme::INSET))
                        .color(self.palette.muted)
                        .child(theme::text(message.to_owned()))
                        .into_element(),
                );
            }
            None => {}
        }
    }

    fn file(&self, source: Source, depth: usize) -> Element {
        let mut model = self.model;
        Row {
            title: source.title(),
            icon: "▤",
            depth,
            selected: self.active == Some(&source),
            palette: self.palette,
            action: Callback::new(move |()| {
                model.write().open(source.clone());
            }),
        }
        .into_element()
    }
}

#[derive(PartialEq)]
struct Row {
    title: String,
    icon: &'static str,
    depth: usize,
    selected: bool,
    palette: Palette,
    action: Callback<(), ()>,
}

impl Component for Row {
    fn render(&self) -> impl IntoElement {
        let mut hover = use_state(|| false);
        let id = use_a11y();
        let focus = use_focus(id);
        let action = self.action.clone();
        let palette = self.palette;
        rect()
            .horizontal()
            .content(Content::flex())
            .width(Size::fill())
            .height(Size::px(theme::ROW))
            .cross_align(Alignment::center())
            .padding(Gaps::new(
                0.,
                theme::GAP,
                0.,
                theme::INSET + self.depth.min(10) as f32 * theme::INSET,
            ))
            .spacing(theme::GAP)
            .a11y_id(id)
            .a11y_focusable(true)
            .a11y_role(AccessibilityRole::Button)
            .background(if self.selected {
                palette.selected
            } else if hover() {
                palette.hover
            } else {
                palette.panel
            })
            .map(
                (focus() == Focus::Keyboard).then(|| palette.outline(true)),
                |el, border| el.border(border),
            )
            .on_pointer_enter(move |_| hover.set(true))
            .on_pointer_leave(move |_| hover.set(false))
            .on_press(move |event: Event<PressEventData>| {
                id.request_focus();
                event.stop_propagation();
                action.call(());
            })
            .child(label().color(palette.muted).text(self.icon))
            .child(theme::text(self.title.clone()).width(Size::flex(1.)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn lists_one_level_and_expands_or_collapses() {
        let root = tempfile::tempdir().unwrap();
        let child = root.path().join("folder");
        fs::create_dir(&child).unwrap();
        fs::write(child.join("nested.pdf"), b"").unwrap();
        fs::write(root.path().join("note.pdf"), b"").unwrap();
        let entries = list(root.path(), root.path()).unwrap();
        assert_eq!(entries.len(), 2);
        assert!(entries[0].directory);
        assert!(list(root.path(), &root.path().join("invalid")).is_err());
        let mut tree = Tree::default();
        assert!(tree.toggle(root.path()).is_some());
        assert!(tree.toggle(&child).is_some());
        assert!(tree.toggle(root.path()).is_none());
        assert!(tree.open.is_empty());
    }
}

#[cfg(all(test, unix))]
#[test]
fn directory_listing_skips_symlink_components() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let link = root.path().join("link");
    std::os::unix::fs::symlink(outside.path(), &link).unwrap();
    assert!(list(root.path(), root.path()).unwrap().is_empty());
    assert!(list(root.path(), &link).is_err());
    assert!(list(root.path(), outside.path()).is_err());
}
