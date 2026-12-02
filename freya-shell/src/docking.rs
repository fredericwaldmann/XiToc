use freya::prelude::*;

use crate::{
    canvas::{EditorCanvas, Pointer},
    theme::{self, Palette},
    workspace::{Destination, Edge, Group, GroupId, Node, ViewId, Workspace},
};

#[derive(Clone, Copy, PartialEq)]
pub struct Dock {
    pub model: State<Workspace>,
    pub pointer: State<Pointer>,
    pub palette: Palette,
}

impl Component for Dock {
    fn render(&self) -> impl IntoElement {
        let model = self.model;
        let mut root = use_state(|| model.peek().root.clone());
        use_side_effect(move || {
            let model = model.read();
            if model.root != *root.peek() {
                root.set(model.root.clone());
            }
        });
        rect()
            .expanded()
            .background(self.palette.empty)
            .maybe_child(root.read().clone().map(|node| draw_node(node, *self)))
            .maybe_child(root.peek().is_none().then(|| {
                rect()
                    .expanded()
                    .main_align(Alignment::center())
                    .cross_align(Alignment::center())
                    .color(self.palette.muted)
                    .child("Open a document from the Explorer or create a new one")
            }))
    }
}

fn draw_node(node: Node, dock: Dock) -> Element {
    match node {
        Node::Group(group) => EditorGroup { group, dock }.into_element(),
        Node::Split { .. } => Split { node, dock }.into_element(),
    }
}

#[derive(PartialEq)]
struct Split {
    node: Node,
    dock: Dock,
}

impl Component for Split {
    fn render_key(&self) -> DiffKey {
        match &self.node {
            Node::Split { id, .. } => DiffKey::U64(id.0),
            Node::Group(_) => unreachable!("split component requires a split node"),
        }
    }

    fn render(&self) -> impl IntoElement {
        let Node::Split {
            id,
            horizontal,
            ratio,
            first,
            second,
        } = &self.node
        else {
            unreachable!("Split only renders split nodes");
        };
        let id = *id;
        let mut model = self.dock.model;
        let resize = use_state(ResizableContext::default);
        // Read from Freya's public resize controller and persist the measured ratio.
        use_side_effect(move || {
            let panels = resize.read().panels();
            if let [first, second] = panels.as_slice() {
                let ratio = (first.size / (first.size + second.size)).clamp(0.05, 0.95);
                if model
                    .peek()
                    .ratio(id)
                    .is_some_and(|old| (old - ratio).abs() > 0.0001)
                {
                    model.write().resize(id, ratio);
                }
            }
        });
        let initial = *use_state(|| *ratio).read();
        ResizableContainer::new()
            .expanded()
            .direction(if *horizontal {
                Direction::Horizontal
            } else {
                Direction::Vertical
            })
            .controller(resize.into_writable())
            .panel(
                ResizablePanel::new(PanelSize::percent(initial * 100.))
                    .min_size(5.)
                    .child(draw_node(*first.clone(), self.dock)),
            )
            .panel(
                ResizablePanel::new(PanelSize::percent((1. - initial) * 100.))
                    .min_size(5.)
                    .child(draw_node(*second.clone(), self.dock)),
            )
    }
}

// Each Freya DockingArea renders one panel. Its drag context is global by payload
// type, so all panels participate in the same drag session. The workspace owns
// the tree and delegates divider interactions to ResizableContainer.
struct PanelAdapter {
    panel: DockNode<ViewId, GroupId>,
    model: State<Workspace>,
}

impl DockingModel for PanelAdapter {
    type TabId = ViewId;
    type PanelId = GroupId;
    type DropValue = ViewId;

    fn root(&self) -> Option<&DockNode<ViewId, GroupId>> {
        Some(&self.panel)
    }

    fn set_active(&mut self, group: GroupId, view: ViewId) -> bool {
        self.model
            .into_writable()
            .write_if(|mut model| model.activate(group, view))
    }

    fn on_drop(&mut self, view: ViewId, target: DropTarget<GroupId>) -> bool {
        let destination = match target {
            DropTarget::Tab { panel_id, position } => Destination::Tab(panel_id, position),
            DropTarget::Center(group) => Destination::Center(group),
            DropTarget::Split { panel_id, side } => Destination::Edge(
                panel_id,
                match side {
                    Side::Left => Edge::Left,
                    Side::Right => Edge::Right,
                    Side::Top => Edge::Top,
                    Side::Bottom => Edge::Bottom,
                },
            ),
        };
        self.model
            .into_writable()
            .write_if(|mut model| model.move_view(view, destination))
    }
}

#[derive(PartialEq)]
struct EditorGroup {
    group: Group,
    dock: Dock,
}

impl Component for EditorGroup {
    fn render_key(&self) -> DiffKey {
        DiffKey::U64(self.group.id.0)
    }

    fn render(&self) -> impl IntoElement {
        let mut adapter = use_state(|| PanelAdapter {
            panel: panel(&self.group),
            model: self.dock.model,
        });
        let next = panel(&self.group);
        if adapter.peek().panel != next {
            adapter.write().panel = next;
        }
        let dock = self.dock;
        let group = self.group.id;
        DockingArea::new(
            adapter.into_writable(),
            move |ctx: ContentContext<ViewId, GroupId>| {
                rect()
                    .expanded()
                    .maybe_child(ctx.tab_id.map(|view| EditorCanvas {
                        group,
                        view,
                        model: dock.model,
                        pointer: dock.pointer,
                    }))
                    .into_element()
            },
            move |ctx: TabContext<ViewId>| {
                TabHeader {
                    model: dock.model,
                    group,
                    view: ctx.tab_id,
                    target: ctx.is_drop_target,
                    palette: dock.palette,
                }
                .into_element()
            },
            move |view: ViewId| {
                let title = dock
                    .model
                    .peek()
                    .document(view)
                    .map_or_else(String::new, |doc| doc.source.title());
                rect()
                    .width(Size::px(theme::TAB_WIDTH))
                    .padding(Gaps::new_all(theme::GAP))
                    .background(dock.palette.selected)
                    .color(dock.palette.text)
                    .corner_radius(theme::RADIUS)
                    .child(theme::text(title))
                    .into_element()
            },
            move |ctx: TabBarContext<GroupId>| {
                TabBar {
                    dock,
                    group,
                    tabs: ctx.tab_children,
                }
                .into_element()
            },
        )
        .preview_element(
            rect()
                .expanded()
                .border(dock.palette.outline(true))
                .background(dock.palette.accent.with_a(65)),
        )
    }
}

fn panel(group: &Group) -> DockNode<ViewId, GroupId> {
    DockNode::Panel(DockPanel {
        panel_id: group.id,
        tabs: group.tabs.clone(),
        active_tab_id: Some(group.active),
    })
}

#[derive(PartialEq)]
struct TabHeader {
    model: State<Workspace>,
    group: GroupId,
    view: ViewId,
    target: bool,
    palette: Palette,
}

impl Component for TabHeader {
    fn render(&self) -> impl IntoElement {
        let mut model = self.model;
        let group = self.group;
        let view = self.view;
        let palette = self.palette;
        let mut hover = use_state(|| false);
        let focus_id = use_a11y();
        let focus = use_focus(focus_id);
        let mut context = use_state(|| false);
        let mut info = use_state(|| tab_info(&model.peek(), group, view));
        use_side_effect(move || {
            let next = tab_info(&model.read(), group, view);
            if *info.peek() != next {
                info.set(next);
            }
        });
        let Some((title, dirty, active)) = info.read().clone() else {
            return rect().into_element();
        };
        let menu =
            context().then(|| {
                rect()
                    .position(Position::new_absolute().top(theme::TAB).left(0.))
                    .layer(Layer::Overlay)
                    .child(
                        Menu::new()
                            .on_close(move |_| context.set(false))
                            .child(MenuButton::new().child("Close tab").on_press(move |_| {
                                context.set(false);
                                model.write().close(view);
                            }))
                            .child(MenuButton::new().child("Close editor group").on_press(
                                move |_| {
                                    context.set(false);
                                    model.write().close_group(group);
                                },
                            )),
                    )
            });
        let background = if active {
            palette.selected
        } else if hover() {
            palette.hover
        } else {
            palette.chrome
        };

        rect()
            .horizontal()
            .content(Content::flex())
            .height(Size::px(theme::TAB))
            .width(Size::px(theme::TAB_WIDTH))
            .cross_align(Alignment::center())
            .padding(Gaps::new(0., 0., 0., theme::INSET))
            .spacing(theme::GAP)
            .a11y_id(focus_id)
            .a11y_role(AccessibilityRole::Tab)
            .a11y_focusable(true)
            .background(background)
            .border(palette.outline(self.target || focus() == Focus::Keyboard))
            .a11y_builder(move |node| node.set_selected(active))
            .on_pointer_enter(move |_| hover.set(true))
            .on_pointer_leave(move |_| hover.set(false))
            .on_all_press(move |event: Event<PressEventData>| {
                event.stop_propagation();
                focus_id.request_focus();
                match event.data() {
                    PressEventData::Mouse(mouse) if mouse.button == Some(MouseButton::Right) => {
                        context.set(true);
                    }
                    PressEventData::Mouse(mouse) if mouse.button != Some(MouseButton::Left) => {}
                    _ => {
                        model
                            .into_writable()
                            .write_if(|mut model| model.activate(group, view));
                    }
                }
            })
            .child(theme::text(title).width(Size::flex(1.)))
            .maybe_child(dirty.then(|| label().color(palette.accent).text("•")))
            .child(theme::icon("×", "Close tab", move || {
                model.write().close(view)
            }))
            .maybe_child(menu)
            .into_element()
    }
}

fn tab_info(model: &Workspace, group: GroupId, view: ViewId) -> Option<(String, bool, bool)> {
    let doc = model.document(view)?;
    Some((
        doc.source.title(),
        doc.dirty,
        model.group(group).is_some_and(|group| group.active == view),
    ))
}

#[derive(PartialEq)]
struct TabBar {
    dock: Dock,
    group: GroupId,
    tabs: Vec<Element>,
}

impl Component for TabBar {
    fn render(&self) -> impl IntoElement {
        let mut model = self.dock.model;
        let group = self.group;
        let palette = self.dock.palette;
        let mut open = use_state(|| false);
        let snapshot = model.read();
        let focused = snapshot.focused == Some(group);
        let menu = open().then(|| {
            let mut menu = Menu::new().on_close(move |_| open.set(false));
            if let Some(panel) = snapshot.group(group) {
                for &tab in &panel.tabs {
                    if let Some(doc) = snapshot.document(tab) {
                        menu = menu.child(
                            MenuItem::new()
                                .selected(panel.active == tab)
                                .on_press(move |_| {
                                    model.write().activate(group, tab);
                                    open.set(false);
                                })
                                .child(
                                    theme::text(doc.source.title())
                                        .width(Size::px(theme::MENU_WIDTH)),
                                ),
                        );
                    }
                }
            }
            menu.child(
                MenuButton::new()
                    .child("Close editor group")
                    .on_press(move |_| {
                        open.set(false);
                        model.write().close_group(group);
                    }),
            )
        });
        let control = theme::icon("⌄", "Editor group tabs", move || open.toggle());
        rect()
            .horizontal()
            .content(Content::flex())
            .width(Size::fill())
            .height(Size::px(theme::TAB))
            .background(palette.chrome)
            .border(palette.outline(focused))
            .child(
                ScrollView::new()
                    .direction(Direction::Horizontal)
                    .show_scrollbar(false)
                    .drag_scrolling(false)
                    .invert_scroll_wheel(true)
                    .width(Size::flex(1.))
                    .height(Size::fill())
                    .children(self.tabs.clone()),
            )
            .child(rect().child(control).maybe_child(menu.map(|menu| {
                rect()
                    .position(Position::new_absolute().top(theme::TAB).right(0.))
                    .layer(Layer::Overlay)
                    .child(menu)
            })))
    }
}
