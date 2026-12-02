mod app;
mod canvas;
mod docking;
mod explorer;
mod persistence;
mod theme;
mod workspace;

use freya::prelude::*;

fn main() {
    let path = persistence::config_path();
    let (initial, warning) = persistence::load(path.as_deref());
    let writer = std::rc::Rc::new(persistence::Writer::new(path));
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(move || app::app(&initial, &warning, &writer))
                .with_title("XiToc")
                .with_size(1400., 900.)
                .with_min_size(360., 320.)
                .with_decorations(true)
                .with_resizable(true),
        ),
    );
}
