//! Shell state for the Freya migration in XiToc issue #79.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

macro_rules! id {
    ($name:ident) => {
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        pub struct $name(pub u64);
    };
}

id!(DocumentId);
id!(ViewId);
id!(GroupId);
id!(SplitId);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    Demo(String),
    Untitled(u64),
    File(PathBuf),
}

impl Source {
    pub fn title(&self) -> String {
        match self {
            Self::Demo(title) => title.clone(),
            Self::Untitled(number) => format!("Untitled {number}"),
            Self::File(path) => path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub source: Source,
    pub dirty: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub zoom: f32,
    pub pan: [f32; 2],
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            zoom: 1.,
            pan: [0.; 2],
        }
    }
}

impl Camera {
    pub fn world(self, point: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|axis| (point[axis] - self.pan[axis]) / self.zoom)
    }

    pub fn zoom_at(&mut self, factor: f32, point: [f32; 2]) {
        let world = self.world(point);
        self.zoom = (self.zoom * factor).clamp(0.15, 8.);
        self.pan = std::array::from_fn(|axis| point[axis] - world[axis] * self.zoom);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct View {
    pub document: DocumentId,
    pub camera: Camera,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

impl Edge {
    pub fn horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub id: GroupId,
    pub tabs: Vec<ViewId>,
    pub active: ViewId,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Node {
    Group(Group),
    Split {
        id: SplitId,
        horizontal: bool,
        ratio: f32,
        first: Box<Node>,
        second: Box<Node>,
    },
}

impl Node {
    fn group(&self, id: GroupId) -> Option<&Group> {
        match self {
            Self::Group(group) => (group.id == id).then_some(group),
            Self::Split { first, second, .. } => first.group(id).or_else(|| second.group(id)),
        }
    }

    fn group_mut(&mut self, id: GroupId) -> Option<&mut Group> {
        match self {
            Self::Group(group) => (group.id == id).then_some(group),
            Self::Split { first, second, .. } => {
                first.group_mut(id).or_else(|| second.group_mut(id))
            }
        }
    }

    fn owner(&self, view: ViewId) -> Option<GroupId> {
        match self {
            Self::Group(group) => group.tabs.contains(&view).then_some(group.id),
            Self::Split { first, second, .. } => first.owner(view).or_else(|| second.owner(view)),
        }
    }

    fn collect_tabs(&self, tabs: &mut Vec<ViewId>) {
        match self {
            Self::Group(group) => tabs.extend(&group.tabs),
            Self::Split { first, second, .. } => {
                first.collect_tabs(tabs);
                second.collect_tabs(tabs);
            }
        }
    }

    fn first_group(&self) -> GroupId {
        match self {
            Self::Group(group) => group.id,
            Self::Split { first, .. } => first.first_group(),
        }
    }

    fn split(&mut self, target: GroupId, edge: Edge, id: SplitId, new: Group) -> bool {
        match self {
            Self::Group(group) if group.id == target => {
                let old = Box::new(Self::Group(group.clone()));
                let new = Box::new(Self::Group(new));
                let (first, second) = if matches!(edge, Edge::Left | Edge::Top) {
                    (new, old)
                } else {
                    (old, new)
                };
                *self = Self::Split {
                    id,
                    horizontal: edge.horizontal(),
                    ratio: 0.5,
                    first,
                    second,
                };
                true
            }
            Self::Group(_) => false,
            Self::Split { first, second, .. } => {
                if first.group(target).is_some() {
                    first.split(target, edge, id, new)
                } else {
                    second.split(target, edge, id, new)
                }
            }
        }
    }

    fn normalize(self) -> Option<Self> {
        match self {
            Self::Group(ref group) if group.tabs.is_empty() => None,
            Self::Group(_) => Some(self),
            Self::Split {
                id,
                horizontal,
                ratio,
                first,
                second,
            } => match (first.normalize(), second.normalize()) {
                (Some(first), Some(second)) => Some(Self::Split {
                    id,
                    horizontal,
                    ratio,
                    first: Box::new(first),
                    second: Box::new(second),
                }),
                (child, None) | (None, child) => child,
            },
        }
    }

    fn ratio_mut(&mut self, target: SplitId) -> Option<&mut f32> {
        match self {
            Self::Split { id, ratio, .. } if *id == target => Some(ratio),
            Self::Split { first, second, .. } => {
                first.ratio_mut(target).or_else(|| second.ratio_mut(target))
            }
            Self::Group(_) => None,
        }
    }

    fn validate(&self, ids: &mut BTreeSet<u64>, tabs: &mut BTreeSet<ViewId>) -> bool {
        match self {
            Self::Group(group) => {
                ids.insert(group.id.0)
                    && group.tabs.contains(&group.active)
                    && group.tabs.iter().all(|&tab| tabs.insert(tab))
            }
            Self::Split {
                id,
                ratio,
                first,
                second,
                ..
            } => {
                ids.insert(id.0)
                    && (0.05..=0.95).contains(ratio)
                    && first.validate(ids, tabs)
                    && second.validate(ids, tabs)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    next: u64,
    pub documents: BTreeMap<DocumentId, Document>,
    pub views: BTreeMap<ViewId, View>,
    pub root: Option<Node>,
    pub focused: Option<GroupId>,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            next: 1,
            documents: BTreeMap::new(),
            views: BTreeMap::new(),
            root: None,
            focused: None,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Destination {
    Tab(GroupId, usize),
    Center(GroupId),
    Edge(GroupId, Edge),
}

impl Workspace {
    fn allocate(&mut self) -> u64 {
        let id = self.next;
        self.next += 1;
        id
    }

    fn new_view(&mut self, view: View) -> ViewId {
        let id = ViewId(self.allocate());
        self.views.insert(id, view);
        id
    }

    pub fn group(&self, id: GroupId) -> Option<&Group> {
        self.root.as_ref()?.group(id)
    }

    pub fn active(&self) -> Option<ViewId> {
        Some(self.group(self.focused?)?.active)
    }

    pub fn document(&self, view: ViewId) -> Option<&Document> {
        self.documents.get(&self.views.get(&view)?.document)
    }

    pub fn activate(&mut self, group: GroupId, view: ViewId) -> bool {
        let Some(panel) = self.root.as_mut().and_then(|node| node.group_mut(group)) else {
            return false;
        };
        if !panel.tabs.contains(&view) || (panel.active == view && self.focused == Some(group)) {
            return false;
        }
        panel.active = view;
        self.focused = Some(group);
        true
    }

    pub fn new_document(&mut self) {
        self.open(Source::Untitled(self.next));
    }

    pub fn open(&mut self, source: Source) -> ViewId {
        if let Some((&id, _)) = self.documents.iter().find(|(_, doc)| doc.source == source)
            && let Some((&view, _)) = self.views.iter().find(|(_, view)| view.document == id)
            && let Some(owner) = self.root.as_ref().and_then(|node| node.owner(view))
        {
            if let Some(group) = self.focused.and_then(|id| self.group(id))
                && let Some(&local) = group.tabs.iter().find(|tab| self.views[tab].document == id)
            {
                self.activate(group.id, local);
                return local;
            }
            self.activate(owner, view);
            return view;
        }

        let document = DocumentId(self.allocate());
        self.documents.insert(
            document,
            Document {
                source,
                dirty: false,
            },
        );
        let view = self.new_view(View {
            document,
            camera: Camera::default(),
        });
        if let Some(group) = self
            .focused
            .and_then(|id| self.root.as_mut()?.group_mut(id))
        {
            group.tabs.push(view);
            group.active = view;
        } else {
            let id = GroupId(self.allocate());
            self.root = Some(Node::Group(Group {
                id,
                tabs: vec![view],
                active: view,
            }));
            self.focused = Some(id);
        }
        view
    }

    pub fn cycle(&mut self, reverse: bool) {
        if let Some(group) = self.focused.and_then(|id| self.group(id))
            && let Some(index) = group.tabs.iter().position(|tab| *tab == group.active)
        {
            let count = group.tabs.len();
            let offset = if reverse { count - 1 } else { 1 };
            self.activate(group.id, group.tabs[(index + offset) % count]);
        }
    }

    pub fn split_active(&mut self, edge: Edge) {
        if let Some(group) = self.focused
            && let Some(active) = self.active()
        {
            let duplicate = self.new_view(self.views[&active]);
            self.add_split(group, duplicate, edge);
        }
    }

    fn add_split(&mut self, target: GroupId, view: ViewId, edge: Edge) {
        let id = GroupId(self.allocate());
        let split = SplitId(self.allocate());
        let new = Group {
            id,
            tabs: vec![view],
            active: view,
        };
        if let Some(root) = &mut self.root
            && root.split(target, edge, split, new)
        {
            self.focused = Some(id);
        }
    }

    fn detach(&mut self, owner: GroupId, view: ViewId) {
        if let Some(group) = self.root.as_mut().and_then(|node| node.group_mut(owner))
            && let Some(index) = group.tabs.iter().position(|tab| *tab == view)
        {
            group.tabs.remove(index);
            if group.active == view
                && let Some(&next) = group.tabs.get(index).or(group.tabs.last())
            {
                group.active = next;
            }
        }
    }

    fn normalize(&mut self) {
        self.root = self.root.take().and_then(Node::normalize);
        if self.focused.is_none_or(|group| self.group(group).is_none()) {
            self.focused = self.root.as_ref().map(Node::first_group);
        }
    }

    pub fn close(&mut self, view: ViewId) {
        if let Some(owner) = self.root.as_ref().and_then(|root| root.owner(view))
            && let Some(removed) = self.views.remove(&view)
        {
            self.detach(owner, view);
            self.normalize();
            if !self
                .views
                .values()
                .any(|view| view.document == removed.document)
            {
                self.documents.remove(&removed.document);
            }
        }
    }

    pub fn close_group(&mut self, group: GroupId) {
        if let Some(group) = self.group(group) {
            for view in group.tabs.clone() {
                self.close(view);
            }
        }
    }

    pub fn move_view(&mut self, view: ViewId, destination: Destination) -> bool {
        let Some(owner) = self.root.as_ref().and_then(|root| root.owner(view)) else {
            return false;
        };
        let target = match destination {
            Destination::Tab(group, _)
            | Destination::Center(group)
            | Destination::Edge(group, _) => group,
        };
        let Some(group) = self.group(target) else {
            return false;
        };
        match destination {
            Destination::Edge(_, _) if target == owner && group.tabs.len() == 1 => return false,
            Destination::Center(_) if target == owner => return self.activate(target, view),
            _ => {}
        }

        let mut slot = match destination {
            Destination::Tab(_, index) => index.min(group.tabs.len()),
            _ => group.tabs.len(),
        };
        if target == owner && group.tabs.iter().take(slot).any(|tab| *tab == view) {
            slot -= 1;
        }
        self.detach(owner, view);
        match destination {
            Destination::Edge(_, edge) => self.add_split(target, view, edge),
            _ => {
                if let Some(group) = self.root.as_mut().and_then(|root| root.group_mut(target)) {
                    group.tabs.insert(slot, view);
                    group.active = view;
                    self.focused = Some(target);
                }
            }
        }
        self.normalize();
        true
    }

    pub fn resize(&mut self, split: SplitId, ratio: f32) {
        if ratio.is_finite()
            && let Some(current) = self.root.as_mut().and_then(|root| root.ratio_mut(split))
        {
            *current = ratio.clamp(0.05, 0.95);
        }
    }

    pub fn ratio(&self, split: SplitId) -> Option<f32> {
        fn find(node: &Node, split: SplitId) -> Option<f32> {
            match node {
                Node::Split { id, ratio, .. } if *id == split => Some(*ratio),
                Node::Split { first, second, .. } => {
                    find(first, split).or_else(|| find(second, split))
                }
                Node::Group(_) => None,
            }
        }
        find(self.root.as_ref()?, split)
    }

    pub fn reset_layout(&mut self) {
        if let (Some(active), Some(focused), Some(root)) = (self.active(), self.focused, &self.root)
        {
            let mut tabs = Vec::with_capacity(self.views.len());
            root.collect_tabs(&mut tabs);
            self.root = Some(Node::Group(Group {
                id: focused,
                tabs,
                active,
            }));
        }
    }

    pub fn valid(&self) -> bool {
        let mut ids = BTreeSet::new();
        let mut tabs = BTreeSet::new();
        let layout = match &self.root {
            Some(root) => {
                self.focused.is_some_and(|id| root.group(id).is_some())
                    && root.validate(&mut ids, &mut tabs)
            }
            None => self.focused.is_none(),
        };
        layout
            && tabs.len() == self.views.len()
            && self.views.iter().all(|(id, view)| {
                ids.insert(id.0)
                    && tabs.contains(id)
                    && self.documents.contains_key(&view.document)
                    && (0.15..=8.).contains(&view.camera.zoom)
                    && view.camera.pan.iter().all(|value| value.is_finite())
            })
            && self.documents.keys().all(|id| ids.insert(id.0))
            && ids.last().is_none_or(|&id| id < self.next)
            && (1..u64::MAX / 2).contains(&self.next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo(title: &str) -> Source {
        Source::Demo(title.into())
    }

    #[test]
    fn open_activate_reorder_and_close_tabs() {
        let mut layout = Workspace::default();
        let physics = layout.open(demo("Physics"));
        let maths = layout.open(demo("Mathematics"));
        let group = layout.focused.unwrap();
        assert_eq!(layout.open(demo("Physics")), physics);
        assert_eq!(layout.active(), Some(physics));
        assert!(layout.move_view(maths, Destination::Tab(group, 0)));
        assert_eq!(layout.group(group).unwrap().tabs, [maths, physics]);
        layout.cycle(false);
        assert_eq!(layout.active(), Some(physics));
        layout.close(physics);
        assert_eq!(layout.active(), Some(maths));
        layout.close(maths);
        assert_eq!(layout.root, None);
        assert_eq!(layout.focused, None);
        assert!(layout.documents.is_empty());
        assert!(layout.valid());
    }

    #[test]
    fn splits_share_documents_and_keep_cameras_independent() {
        let mut layout = Workspace::default();
        let original = layout.open(demo("Physics"));
        let original_group = layout.focused.unwrap();
        layout.split_active(Edge::Right);
        let right = layout.active().unwrap();
        let right_group = layout.focused.unwrap();
        assert_ne!(right, original);
        assert_ne!(right_group, original_group);
        assert_eq!(
            layout.views[&original].document,
            layout.views[&right].document
        );
        assert_eq!(layout.documents.len(), 1);

        let camera = &mut layout.views.get_mut(&right).unwrap().camera;
        camera.zoom_at(4., [10., 12.]);
        assert_eq!(camera.world([10., 12.]), [10., 12.]);
        assert_eq!(layout.views[&original].camera, Camera::default());

        layout.split_active(Edge::Bottom);
        let bottom = layout.focused.unwrap();
        let Some(Node::Split {
            id,
            horizontal: true,
            ref second,
            ..
        }) = layout.root
        else {
            panic!("expected horizontal split");
        };
        assert!(matches!(
            second.as_ref(),
            Node::Split {
                horizontal: false,
                ..
            }
        ));
        layout.resize(id, 0.68);
        assert_eq!(layout.ratio(id), Some(0.68));
        assert!(layout.valid());

        layout.close_group(bottom);
        assert_eq!(layout.ratio(id), Some(0.68));
        assert!(layout.group(bottom).is_none());
        assert!(layout.activate(right_group, right));
        layout.reset_layout();
        assert_eq!(layout.active(), Some(right));
        assert_eq!(layout.group(right_group).unwrap().tabs.len(), 2);
        assert!(layout.valid());
    }

    #[test]
    fn drops_move_views_and_clean_up_empty_groups() {
        for edge in [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom] {
            let mut layout = Workspace::default();
            let first = layout.open(demo("First"));
            let second = layout.open(demo("Second"));
            let initial = layout.focused.unwrap();
            assert!(layout.move_view(second, Destination::Edge(initial, edge)));
            let destination = layout.focused.unwrap();
            let Some(Node::Split {
                horizontal,
                first: ref near,
                ..
            }) = layout.root
            else {
                panic!("expected a new split");
            };
            assert_eq!(horizontal, edge.horizontal());
            assert_eq!(
                near.owner(second).is_some(),
                matches!(edge, Edge::Left | Edge::Top)
            );
            assert!(!layout.move_view(second, Destination::Edge(destination, edge)));
            assert!(layout.move_view(first, Destination::Center(destination)));
            assert!(layout.group(initial).is_none());
            assert_eq!(layout.group(destination).unwrap().tabs, [second, first]);
            assert_eq!(layout.views.len(), 2);
            assert!(layout.valid());
        }
    }
}
