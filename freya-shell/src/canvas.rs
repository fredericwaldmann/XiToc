use freya::{
    engine::prelude::{Canvas, ClipOp, Paint, PaintStyle, PathBuilder, SkRect},
    prelude::*,
};

use crate::workspace::{Camera, GroupId, ViewId, Workspace};

pub type Pointer = Option<(ViewId, [f32; 2])>;

#[derive(PartialEq)]
pub struct EditorCanvas {
    pub group: GroupId,
    pub view: ViewId,
    pub model: State<Workspace>,
    pub pointer: State<Pointer>,
}

impl Component for EditorCanvas {
    fn render_key(&self) -> DiffKey {
        DiffKey::U64(self.view.0)
    }

    fn render(&self) -> impl IntoElement {
        let mut model = self.model;
        let group = self.group;
        let view = self.view;
        let mut pointer = self.pointer;
        let mut drag = use_state(|| None::<[f32; 2]>);
        let mut camera = use_state(|| model.peek().views.get(&view).map(|v| v.camera));
        use_side_effect(move || {
            let next = model.read().views.get(&view).map(|v| v.camera);
            if next != *camera.peek() {
                camera.set(next);
            }
        });
        let snapshot = (*camera.read()).unwrap_or_default();
        rect()
            .expanded()
            .overflow(Overflow::Clip)
            .background(RenderCallback::new(move |context| {
                if let RenderTarget::Background { canvas, .. } = &mut context.target {
                    draw(canvas, context.size.width, context.size.height, snapshot);
                }
            }))
            .on_mouse_down(move |event: Event<MouseEventData>| {
                model
                    .into_writable()
                    .write_if(|mut state| state.activate(group, view));
                if event.button == Some(MouseButton::Middle) {
                    drag.set(Some([
                        event.global_location.x as f32,
                        event.global_location.y as f32,
                    ]));
                }
            })
            .on_global_pointer_move(move |event: Event<PointerEventData>| {
                let previous = *drag.peek();
                if let Some(previous) = previous {
                    let position = event.global_location();
                    let next = [position.x as f32, position.y as f32];
                    if let Some(view) = model.write().views.get_mut(&view) {
                        for axis in 0..2 {
                            view.camera.pan[axis] += next[axis] - previous[axis];
                        }
                    }
                    drag.set(Some(next));
                }
            })
            .on_global_pointer_up(move |_| {
                if drag.peek().is_some() {
                    drag.set(None);
                }
            })
            .on_mouse_move(move |event: Event<MouseEventData>| {
                let local = event.element_location;
                pointer.set(Some((view, [local.x as f32, local.y as f32])));
            })
            .on_pointer_leave(move |_| {
                if pointer.peek().is_some_and(|(id, _)| id == view) {
                    pointer.set(None);
                }
            })
            .on_wheel(move |event: Event<WheelEventData>| {
                if event.delta_y != 0.
                    && let Some(view) = model.write().views.get_mut(&view)
                {
                    let point = [
                        event.element_location.x as f32,
                        event.element_location.y as f32,
                    ];
                    let factor = if event.delta_y > 0. { 1.12 } else { 1. / 1.12 };
                    view.camera.zoom_at(factor, point);
                }
            })
    }
}

fn draw(canvas: &Canvas, width: f32, height: f32, camera: Camera) {
    let bounds = SkRect::from_xywh(0., 0., width, height);
    let saved = canvas.save();
    canvas.clip_rect(bounds, ClipOp::Intersect, false);
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgb(248, 250, 253));
    canvas.draw_rect(bounds, &paint);

    // Render the grid in viewport coordinates to keep its line count bounded.
    let step = 24. * camera.zoom;
    let step = if step < 12. { step * 4. } else { step };
    paint.set_color(Color::from_rgb(222, 229, 239));
    for axis in 0..2 {
        let mut offset = camera.pan[axis].rem_euclid(step);
        let limit = [width, height][axis];
        while offset < limit {
            if axis == 0 {
                canvas.draw_line((offset, 0.), (offset, height), &paint);
            } else {
                canvas.draw_line((0., offset), (width, offset), &paint);
            }
            offset += step;
        }
    }

    canvas.translate((camera.pan[0], camera.pan[1]));
    canvas.scale((camera.zoom, camera.zoom));
    paint.set_anti_alias(true);
    paint.set_color(Color::from_rgb(42, 106, 174));
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(2.);
    canvas.draw_rect(SkRect::from_xywh(48., 48., 104., 72.), &paint);
    canvas.draw_circle((204., 84.), 28., &paint);
    canvas.draw_line((48., 152.), (232., 152.), &paint);
    let mut path = PathBuilder::new();
    path.move_to((48., 210.))
        .cubic_to((101., 155.), (168., 266.), (232., 210.));
    canvas.draw_path(&path.detach(), &paint);
    canvas.restore_to_count(saved);
}
