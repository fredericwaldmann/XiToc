use freya::prelude::*;

pub const TOOLBAR: f32 = 40.;
pub const MENU_WIDTH: f32 = 205.;
pub const MENU_SCROLL_THRESHOLD: f32 = 425.;
pub const MENU_GAP: f32 = 4.;
pub const MENU_CHROME: f32 = MENU_GAP * 2.;
pub const TAB: f32 = 32.;
pub const TAB_WIDTH: f32 = 156.;
pub const STATUS: f32 = 24.;
pub const ROW: f32 = 28.;
pub const CONTROL: f32 = 28.;
pub const GAP: f32 = 6.;
pub const INSET: f32 = 10.;
pub const DIVIDER: f32 = 4.;
pub const BORDER: f32 = 1.;
pub const RADIUS: f32 = 5.;
pub const TEXT: f32 = 13.;
pub const SMALL: f32 = 11.;
pub const ICON: f32 = 17.;

#[derive(Clone, Copy, PartialEq)]
pub struct Palette {
    pub chrome: Color,
    pub panel: Color,
    pub surface: Color,
    pub empty: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub selected: Color,
    pub hover: Color,
    pub accent: Color,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        let rgb = Color::from_rgb;
        if dark {
            Self {
                chrome: rgb(27, 32, 40),
                panel: rgb(24, 29, 36),
                surface: rgb(36, 43, 53),
                empty: rgb(16, 21, 28),
                border: rgb(53, 62, 74),
                text: rgb(230, 234, 240),
                muted: rgb(156, 168, 185),
                selected: rgb(41, 68, 63),
                hover: rgb(47, 56, 69),
                accent: rgb(115, 199, 188),
            }
        } else {
            Self {
                chrome: rgb(246, 247, 249),
                panel: rgb(240, 242, 245),
                surface: Color::WHITE,
                empty: rgb(223, 227, 233),
                border: rgb(217, 222, 230),
                text: rgb(32, 39, 49),
                muted: rgb(99, 112, 131),
                selected: rgb(221, 237, 233),
                hover: rgb(229, 233, 239),
                accent: rgb(37, 107, 104),
            }
        }
    }

    pub fn outline(self, active: bool) -> Border {
        Border::new()
            .width(BORDER)
            .alignment(BorderAlignment::Inner)
            .fill(if active { self.accent } else { self.border })
    }
}

pub fn native(dark: bool) -> Theme {
    let mut theme = if dark { dark_theme() } else { light_theme() };
    let palette = Palette::new(dark);
    let colors = &mut theme.colors;
    colors.primary = palette.accent;
    colors.secondary = palette.selected;
    colors.tertiary = palette.accent;
    colors.background = palette.surface;
    colors.surface_primary = palette.chrome;
    colors.surface_secondary = palette.hover;
    colors.surface_tertiary = palette.surface;
    colors.text_primary = palette.text;
    colors.text_secondary = palette.muted;
    colors.border = palette.border;
    colors.border_focus = palette.accent;
    colors.active = palette.selected;
    colors.focus = palette.selected;
    theme
}

pub fn icon(symbol: &'static str, name: &'static str, action: impl FnMut() + 'static) -> Element {
    let mut action = action;
    TooltipContainer::new(Tooltip::new_text(name))
        .child(
            Button::new()
                .compact()
                .flat()
                .width(Size::px(CONTROL))
                .height(Size::px(CONTROL))
                .on_press(move |event: Event<PressEventData>| {
                    event.stop_propagation();
                    action();
                })
                .child(label().font_size(ICON).a11y_alt(name).text(symbol)),
        )
        .into_element()
}

pub fn text(value: impl Into<String>) -> Label {
    label()
        .max_lines(1)
        .text_overflow(TextOverflow::Ellipsis)
        .font_size(TEXT)
        .text(value.into())
}
