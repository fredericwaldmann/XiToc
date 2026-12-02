use freya::prelude::*;

use crate::{
    canvas::Pointer,
    docking::Dock,
    explorer::Explorer,
    persistence::{self, Preferences, SIDEBAR_MAX, SIDEBAR_MIN, Session, Writer},
    theme::{self, Palette},
    workspace::{Edge, Workspace},
};

pub fn app(
    initial: &Session,
    warning: &Option<String>,
    writer: &std::rc::Rc<Writer>,
) -> impl IntoElement + use<> {
    let model = use_state(|| initial.workspace.clone());
    let preferences = use_state(|| initial.preferences.clone());
    let status = use_state(|| warning.clone());
    let mut native_theme = use_init_theme(|| theme::native(preferences.peek().dark));
    let dark = preferences.read().dark;
    use_side_effect_with_deps(&dark, move |dark| native_theme.set(theme::native(*dark)));
    let writer = writer.clone();
    use_side_effect(move || {
        writer.submit(Session::new(
            model.read().clone(),
            preferences.read().clone(),
        ));
    });

    let pointer = use_state(|| None::<(crate::workspace::ViewId, [f32; 2])>);
    let controls = Controls {
        model,
        preferences,
        status,
        choosing: use_state(|| false),
        dialog: use_state(|| None),
    };
    let palette = Palette::new(dark);
    rect()
        .expanded()
        .content(Content::flex())
        .background(palette.chrome)
        .color(palette.text)
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            if controls.dialog.peek().is_none()
                && !*controls.choosing.peek()
                && let Some(command) = shortcut(&event)
            {
                event.prevent_default();
                controls.run(command);
            }
        })
        .child(Toolbar { controls, palette })
        .child(Body {
            controls,
            pointer,
            palette,
        })
        .child(StatusBar {
            controls,
            pointer,
            palette,
        })
        .maybe_child((controls.dialog)().map(|dialog| dialog_element(controls, dialog)))
}

#[derive(Clone, Copy, PartialEq)]
enum Dialog {
    Settings,
    About,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Command {
    New,
    OpenFolder,
    Close,
    Exit,
    Sidebar,
    Right,
    Down,
    Reset,
    Theme,
    Settings,
    About,
    Cycle(bool),
}

fn shortcut(event: &KeyboardEventData) -> Option<Command> {
    if event.modifiers.intersects(Modifiers::ALT) {
        return None;
    }
    let shift = event.modifiers.contains(Modifiers::SHIFT);
    // The desktop reserves Command+Tab for switching applications on macOS.
    if event.code == Code::Tab && event.modifiers.contains(Modifiers::CONTROL) {
        return Some(Command::Cycle(shift));
    }
    if !event.modifiers.contains(Modifiers::ctrl_or_meta()) {
        return None;
    }
    match event.code {
        Code::KeyT if !shift => Some(Command::New),
        Code::KeyW if !shift => Some(Command::Close),
        Code::KeyB if !shift => Some(Command::Sidebar),
        Code::Backslash => Some(if shift { Command::Down } else { Command::Right }),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Controls {
    model: State<Workspace>,
    preferences: State<Preferences>,
    status: State<Option<String>>,
    choosing: State<bool>,
    dialog: State<Option<Dialog>>,
}

impl Controls {
    fn run(mut self, command: Command) {
        match command {
            Command::New => self.model.write().new_document(),
            Command::Close => {
                let view = self.model.peek().active();
                if let Some(view) = view {
                    self.model.write().close(view);
                }
            }
            Command::Sidebar => {
                let mut prefs = self.preferences.write();
                prefs.sidebar = !prefs.sidebar;
            }
            Command::Right => self.model.write().split_active(Edge::Right),
            Command::Down => self.model.write().split_active(Edge::Bottom),
            Command::Theme => {
                let mut prefs = self.preferences.write();
                prefs.dark = !prefs.dark;
            }
            Command::Reset => {
                self.model.write().reset_layout();
                let mut prefs = self.preferences.write();
                prefs.sidebar = true;
                prefs.sidebar_width = persistence::SIDEBAR_DEFAULT;
                self.status.set(None);
            }
            Command::Cycle(reverse) => self.model.write().cycle(reverse),
            Command::Exit => Platform::get().close_window(Platform::window_id()),
            Command::Settings => self.dialog.set(Some(Dialog::Settings)),
            Command::About => self.dialog.set(Some(Dialog::About)),
            Command::OpenFolder if !*self.choosing.peek() => {
                self.choosing.set(true);
                spawn(async move {
                    if let Some(folder) = rfd::AsyncFileDialog::new().pick_folder().await {
                        let mut preferences = self.preferences.write();
                        preferences.sidebar = true;
                        preferences.folder = Some(folder.path().to_owned());
                        self.status.set(None);
                    }
                    self.choosing.set(false);
                });
            }
            Command::OpenFolder => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Dropdown {
    Split,
    Application,
}

#[derive(PartialEq)]
struct Toolbar {
    controls: Controls,
    palette: Palette,
}

impl Component for Toolbar {
    fn render(&self) -> impl IntoElement {
        let controls = self.controls;
        let palette = self.palette;
        let mut dropdown = use_state(|| None);
        let active = dropdown();
        let entries = |kind| {
            active.filter(|value| *value == kind).map(|_| {
                let available = controls.model.read().active().is_some();
                let menu = Menu::new().on_close(move |_| dropdown.set(None));
                let mut rows = Vec::new();
                for (section, items) in menu_entries(kind) {
                    if !section.is_empty() {
                        rows.push(
                            rect()
                                .padding(Gaps::new(theme::GAP, theme::INSET, 0., theme::INSET))
                                .font_size(theme::SMALL)
                                .color(palette.muted)
                                .child(*section)
                                .into_element(),
                        );
                    }
                    for &(title, command) in *items {
                        let enabled = command.filter(|command| {
                            available
                                || !matches!(
                                    command,
                                    Command::Close | Command::Right | Command::Down
                                )
                        });
                        let padding =
                            Gaps::new(theme::MENU_GAP, theme::INSET, theme::MENU_GAP, theme::INSET);
                        rows.push(if let Some(command) = enabled {
                            MenuItem::new()
                                .padding(padding)
                                .child(theme::text(title))
                                .on_press(move |_| {
                                    dropdown.set(None);
                                    controls.run(command);
                                })
                                .into_element()
                        } else {
                            rect()
                                .padding(padding)
                                .a11y_role(AccessibilityRole::MenuItem)
                                .a11y_enabled(false)
                                .color(palette.muted)
                                .child(theme::text(title))
                                .into_element()
                        });
                    }
                }
                let height = Platform::get().current_window().root_size.read().height;
                let menu = if kind == Dropdown::Application && height < theme::MENU_SCROLL_THRESHOLD
                {
                    menu.child(
                        ScrollView::new()
                            .width(Size::px(theme::MENU_WIDTH))
                            .height(Size::px((height - theme::TOOLBAR * 2.).max(theme::CONTROL)))
                            .children(rows),
                    )
                } else {
                    menu.child(rect().width(Size::px(theme::MENU_WIDTH)).children(rows))
                };
                rect()
                    .position(
                        Position::new_absolute()
                            .left(theme::CONTROL - theme::MENU_WIDTH - theme::MENU_CHROME)
                            .top(theme::CONTROL),
                    )
                    .layer(Layer::Overlay)
                    .child(menu)
            })
        };
        rect()
            .horizontal()
            .content(Content::flex())
            .width(Size::fill())
            .height(Size::px(theme::TOOLBAR))
            .padding(Gaps::new_all(theme::GAP))
            .spacing(theme::GAP)
            .cross_align(Alignment::center())
            .border(palette.outline(false))
            .child(theme::icon("◫", "Toggle Explorer", move || {
                controls.run(Command::Sidebar)
            }))
            .child(theme::icon("+", "New document", move || {
                controls.run(Command::New)
            }))
            .child(rect().width(Size::flex(1.)))
            .child(
                rect()
                    .child(theme::icon("⊞", "Split editor", move || {
                        dropdown.set((active != Some(Dropdown::Split)).then_some(Dropdown::Split));
                    }))
                    .maybe_child(entries(Dropdown::Split)),
            )
            .child(theme::icon("⚙", "Settings", move || {
                controls.run(Command::Settings)
            }))
            .child(
                rect()
                    .child(theme::icon("⋮", "Application menu", move || {
                        dropdown.set(
                            (active != Some(Dropdown::Application))
                                .then_some(Dropdown::Application),
                        );
                    }))
                    .maybe_child(entries(Dropdown::Application)),
            )
    }
}

type MenuSection = (&'static str, &'static [(&'static str, Option<Command>)]);

fn menu_entries(kind: Dropdown) -> &'static [MenuSection] {
    use Command::*;
    match kind {
        Dropdown::Split => &[(
            "",
            &[
                ("Split Editor Right", Some(Right)),
                ("Split Editor Down", Some(Down)),
            ],
        )],
        Dropdown::Application => &[
            (
                "File",
                &[
                    ("New Document", Some(New)),
                    ("Open Folder…", Some(OpenFolder)),
                    ("Close Document", Some(Close)),
                    ("Exit", Some(Exit)),
                ],
            ),
            ("Edit", &[("Undo", None), ("Redo", None)]),
            (
                "View",
                &[
                    ("Toggle Sidebar", Some(Sidebar)),
                    ("Split Editor Right", Some(Right)),
                    ("Split Editor Down", Some(Down)),
                    ("Reset Workspace Layout", Some(Reset)),
                    ("Toggle Theme", Some(Theme)),
                ],
            ),
            ("Help", &[("About XiToc", Some(About))]),
        ],
    }
}

fn dialog_element(mut controls: Controls, dialog: Dialog) -> Element {
    Popup::new()
        .on_close_request(move |_| controls.dialog.set(None))
        .child(PopupTitle::new(match dialog {
            Dialog::Settings => "Workspace settings".to_owned(),
            Dialog::About => "About XiToc".to_owned(),
        }))
        .child(
            PopupContent::new().child(match dialog {
                Dialog::Settings => Button::new()
                    .child("Toggle light / dark theme")
                    .on_press(move |_| controls.run(Command::Theme))
                    .into_element(),
                Dialog::About => label()
                    .text("XiToc · Freya workspace preview")
                    .into_element(),
            }),
        )
        .child(
            PopupButtons::new().child(
                Button::new()
                    .child("Done")
                    .on_press(move |_| controls.dialog.set(None)),
            ),
        )
        .into_element()
}

#[derive(PartialEq)]
struct Body {
    controls: Controls,
    pointer: State<Pointer>,
    palette: Palette,
}

impl Component for Body {
    fn render(&self) -> impl IntoElement {
        let palette = self.palette;
        let mut preferences = self.controls.preferences;
        let prefs = preferences.read();
        let mut measured = use_state(|| 1400_f32);
        let mut drag = use_state(|| None::<(f64, f32)>);
        let max_width = (measured() - 180. - theme::DIVIDER).min(SIDEBAR_MAX);
        let sidebar = (prefs.sidebar && max_width >= SIDEBAR_MIN).then(|| {
            let width = prefs.sidebar_width.clamp(SIDEBAR_MIN, max_width);
            let key = prefs
                .folder
                .as_ref()
                .map_or_else(String::new, |path| path.to_string_lossy().into_owned());
            rect()
                .horizontal()
                .height(Size::fill())
                .width(Size::px(width + theme::DIVIDER))
                .child(
                    rect()
                        .height(Size::fill())
                        .width(Size::px(width))
                        .overflow(Overflow::Clip)
                        .key(key)
                        .child(Explorer {
                            root: prefs.folder.clone(),
                            model: self.controls.model,
                            palette,
                        }),
                )
                .child(
                    rect()
                        .height(Size::fill())
                        .width(Size::px(theme::DIVIDER))
                        .background(palette.border)
                        .cursor(CursorIcon::ColResize)
                        .on_pointer_down(move |event: Event<PointerEventData>| {
                            if event.data().is_primary() {
                                drag.set(Some((event.global_location().x, width)));
                            }
                        }),
                )
        });

        rect()
            .horizontal()
            .content(Content::flex())
            .width(Size::fill())
            .height(Size::flex(1.))
            .on_sized(move |event: Event<SizedEventData>| {
                let width = event.area.width();
                if width != *measured.peek() {
                    measured.set(width);
                }
            })
            .on_capture_global_pointer_move(move |event: Event<PointerEventData>| {
                let initial = *drag.peek();
                let max = (*measured.peek() - 180. - theme::DIVIDER).min(SIDEBAR_MAX);
                if let Some((start, width)) = initial
                    && max >= SIDEBAR_MIN
                {
                    preferences.write().sidebar_width = (width
                        + (event.global_location().x - start) as f32)
                        .clamp(SIDEBAR_MIN, max);
                }
            })
            .on_global_pointer_up(move |_| {
                if drag.peek().is_some() {
                    drag.set(None);
                }
            })
            .maybe_child(sidebar)
            .child(
                rect()
                    .width(Size::flex(1.))
                    .height(Size::fill())
                    .overflow(Overflow::Clip)
                    .child(Dock {
                        model: self.controls.model,
                        pointer: self.pointer,
                        palette,
                    }),
            )
    }
}

#[derive(PartialEq)]
struct StatusBar {
    controls: Controls,
    pointer: State<Pointer>,
    palette: Palette,
}

impl Component for StatusBar {
    fn render(&self) -> impl IntoElement {
        let model = self.controls.model.read();
        let active = model.active();
        let name = active
            .and_then(|view| model.document(view))
            .map(|doc| doc.source.title());
        let camera = active
            .and_then(|id| model.views.get(&id))
            .map(|view| view.camera);
        let position = self
            .pointer
            .read()
            .filter(|(id, _)| Some(*id) == active)
            .map(|(_, pos)| pos);
        let status = self.controls.status.read().clone().unwrap_or_else(|| {
            if *self.controls.choosing.read() {
                "Opening folder…".into()
            } else {
                "Workspace ready".into()
            }
        });
        let zoom = camera.map(|camera| format!("{:.0}%", camera.zoom * 100.));
        let coords = camera.zip(position).map(|(camera, point)| {
            let [x, y] = camera.world(point);
            format!("X {x:.0}  Y {y:.0}")
        });
        rect()
            .horizontal()
            .content(Content::flex())
            .width(Size::fill())
            .height(Size::px(theme::STATUS))
            .padding(Gaps::new(0., theme::INSET, 0., theme::INSET))
            .spacing(theme::INSET)
            .cross_align(Alignment::center())
            .border(self.palette.outline(false))
            .font_size(theme::SMALL)
            .color(self.palette.muted)
            .child(label().max_lines(1).text(status))
            .child(
                label()
                    .max_lines(1)
                    .width(Size::flex(1.))
                    .text(name.unwrap_or_default()),
            )
            .maybe_child(coords)
            .maybe_child(zoom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_resolve_to_shared_commands() {
        let event = |code, modifiers| {
            KeyboardEventData::new(Key::Named(NamedKey::Unidentified), code, modifiers)
        };
        let modifier = Modifiers::ctrl_or_meta();
        assert_eq!(shortcut(&event(Code::KeyT, modifier)), Some(Command::New));
        assert_eq!(
            shortcut(&event(Code::Tab, Modifiers::CONTROL | Modifiers::SHIFT)),
            Some(Command::Cycle(true))
        );
        assert_eq!(
            shortcut(&event(Code::Backslash, modifier | Modifiers::SHIFT)),
            Some(Command::Down)
        );
        assert_eq!(shortcut(&event(Code::KeyW, Modifiers::empty())), None);
    }
}
