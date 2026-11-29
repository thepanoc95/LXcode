//! LXcode desktop application.

mod app;
mod editor;
mod theme;
mod ui;

use iced::window;
use iced::Size;

fn main() -> iced::Result {
    iced::application(app::App::bootstrap, app::App::update, app::App::view)
        .title(app::App::title)
        .theme(app::theme)
        .default_font(theme::ui())
        .font(include_bytes!("../fonts/DejaVuSans.ttf").as_slice())
        .font(include_bytes!("../fonts/DejaVuSans-Bold.ttf").as_slice())
        .font(include_bytes!("../fonts/JetBrainsMono-Regular.ttf").as_slice())
        .font(include_bytes!("../fonts/JetBrainsMono-Bold.ttf").as_slice())
        .antialiasing(true)
        .window(window::Settings {
            size: Size::new(1440.0, 900.0),
            min_size: Some(Size::new(1080.0, 680.0)),
            ..window::Settings::default()
        })
        .subscription(app::App::subscription)
        .run()
}
