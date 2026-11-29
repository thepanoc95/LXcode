//! Xcode-inspired dark theme for the LXcode desktop UI.
//!
//! Colors follow Xcode's dark appearance: near-black editor, graphite chrome,
//! a single blue accent, and the familiar syntax palette. Widget styles are
//! defined here so the whole interface stays visually consistent.

use iced::widget::{button, container, text_editor, text_input};
use iced::{Background, Border, Color, Font, Shadow, Theme};
use lxcode_core::highlight::TokenKind;

pub const UI_FAMILY: &str = "DejaVu Sans";
pub const MONO_FAMILY: &str = "JetBrains Mono";

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

pub mod palette {
    use super::{rgb, rgba};
    use iced::Color;

    pub const WINDOW: Color = rgb(0x1B, 0x1B, 0x1F);
    pub const TOOLBAR: Color = rgb(0x2C, 0x2C, 0x31);
    pub const TOOLBAR_HOVER: Color = rgb(0x39, 0x39, 0x40);
    pub const TOOLBAR_PRESSED: Color = rgb(0x44, 0x44, 0x4C);
    pub const SIDEBAR: Color = rgb(0x25, 0x25, 0x2A);
    pub const SIDEBAR_HEADER: Color = rgb(0x2A, 0x2A, 0x30);
    pub const EDITOR: Color = rgb(0x1F, 0x1F, 0x24);
    pub const TAB_BAR: Color = rgb(0x23, 0x23, 0x28);
    pub const TAB_ACTIVE: Color = rgb(0x1F, 0x1F, 0x24);
    pub const INSPECTOR: Color = rgb(0x25, 0x25, 0x2A);
    pub const CONSOLE: Color = rgb(0x1C, 0x1C, 0x21);
    pub const FIELD: Color = rgb(0x1A, 0x1A, 0x1E);
    pub const BORDER: Color = rgb(0x3A, 0x3A, 0x41);
    pub const BORDER_SOFT: Color = rgb(0x31, 0x31, 0x37);
    pub const SELECTION: Color = rgb(0x2C, 0x4F, 0x7A);
    pub const ROW_HOVER: Color = rgba(0xFF, 0xFF, 0xFF, 0.055);
    pub const ROW_SELECTED: Color = rgb(0x37, 0x3B, 0x45);

    pub const TEXT: Color = rgb(0xE8, 0xE8, 0xEA);
    pub const TEXT_STRONG: Color = rgb(0xFF, 0xFF, 0xFF);
    pub const SECONDARY: Color = rgb(0xA2, 0xA2, 0xAB);
    pub const TERTIARY: Color = rgb(0x75, 0x75, 0x7E);
    pub const DISABLED: Color = rgb(0x5A, 0x5A, 0x63);

    pub const ACCENT: Color = rgb(0x0A, 0x84, 0xFF);
    pub const GREEN: Color = rgb(0x2F, 0xA1, 0x4C);
    pub const GREEN_BRIGHT: Color = rgb(0x4C, 0xD9, 0x6A);
    pub const RED: Color = rgb(0xFF, 0x6B, 0x62);
    pub const YELLOW: Color = rgb(0xE8, 0xC5, 0x4A);
    pub const ORANGE: Color = rgb(0xE8, 0x8A, 0x3C);

    pub const SYN_KEYWORD: Color = rgb(0xFC, 0x5F, 0xA3);
    pub const SYN_STRING: Color = rgb(0xFC, 0x6A, 0x5D);
    pub const SYN_COMMENT: Color = rgb(0x7F, 0x8F, 0x98);
    pub const SYN_NUMBER: Color = rgb(0xD0, 0xBF, 0x69);
    pub const SYN_TYPE: Color = rgb(0x5D, 0xD8, 0xFF);
    pub const SYN_ATTRIBUTE: Color = rgb(0xFD, 0x8F, 0x3F);
    pub const SYN_FUNCTION: Color = rgb(0x67, 0xB7, 0xFF);
    pub const SYN_CONSTANT: Color = rgb(0xA1, 0x67, 0xE6);
    pub const SYN_LIFETIME: Color = rgb(0xD0, 0xBF, 0x69);
}

pub fn ui() -> Font {
    Font::with_name(UI_FAMILY)
}

pub fn ui_bold() -> Font {
    Font {
        weight: iced::font::Weight::Bold,
        ..Font::with_name(UI_FAMILY)
    }
}

pub fn mono() -> Font {
    Font::with_name(MONO_FAMILY)
}

pub fn mono_bold() -> Font {
    Font {
        weight: iced::font::Weight::Bold,
        ..Font::with_name(MONO_FAMILY)
    }
}

pub fn from_hex(value: u32) -> Color {
    rgb(
        ((value >> 16) & 0xFF) as u8,
        ((value >> 8) & 0xFF) as u8,
        (value & 0xFF) as u8,
    )
}

pub fn syntax_color(kind: TokenKind) -> Color {
    match kind {
        TokenKind::Keyword => palette::SYN_KEYWORD,
        TokenKind::Type => palette::SYN_TYPE,
        TokenKind::String => palette::SYN_STRING,
        TokenKind::Comment => palette::SYN_COMMENT,
        TokenKind::Number => palette::SYN_NUMBER,
        TokenKind::Preprocessor => palette::SYN_ATTRIBUTE,
        TokenKind::Attribute => palette::SYN_ATTRIBUTE,
        TokenKind::Constant => palette::SYN_CONSTANT,
        TokenKind::Lifetime => palette::SYN_LIFETIME,
        TokenKind::Function => palette::SYN_FUNCTION,
        TokenKind::Plain => palette::TEXT,
    }
}

pub fn window(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::WINDOW)),
        text_color: Some(palette::TEXT),
        ..container::Style::default()
    }
}

pub fn toolbar(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::TOOLBAR)),
        border: Border {
            color: palette::BORDER,
            width: 0.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn chrome(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::TOOLBAR)),
        ..container::Style::default()
    }
}

pub fn sidebar(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::SIDEBAR)),
        ..container::Style::default()
    }
}

pub fn inspector(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::INSPECTOR)),
        ..container::Style::default()
    }
}

pub fn editor_pane(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::EDITOR)),
        ..container::Style::default()
    }
}

pub fn header(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::SIDEBAR_HEADER)),
        ..container::Style::default()
    }
}

pub fn tab_bar(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::TAB_BAR)),
        ..container::Style::default()
    }
}

pub fn tab_active(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::TAB_ACTIVE)),
        ..container::Style::default()
    }
}

pub fn console(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::CONSOLE)),
        ..container::Style::default()
    }
}

pub fn status_bar(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::TOOLBAR)),
        ..container::Style::default()
    }
}

pub fn separator(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::BORDER_SOFT)),
        ..container::Style::default()
    }
}

pub fn field_background(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::FIELD)),
        border: Border {
            color: palette::BORDER_SOFT,
            width: 1.0,
            radius: 5.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn card(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::SIDEBAR_HEADER)),
        border: Border {
            color: palette::BORDER_SOFT,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn chrome_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => palette::TOOLBAR_HOVER,
        button::Status::Pressed => palette::TOOLBAR_PRESSED,
        button::Status::Disabled => palette::TOOLBAR,
        _ => palette::TOOLBAR,
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: palette::TEXT,
        border: Border {
            color: palette::BORDER_SOFT,
            width: 1.0,
            radius: 5.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn chrome_button_active(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => palette::TOOLBAR_PRESSED,
        _ => palette::ROW_SELECTED,
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: palette::TEXT_STRONG,
        border: Border {
            color: palette::BORDER,
            width: 1.0,
            radius: 5.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn build_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => palette::GREEN_BRIGHT,
        button::Status::Pressed => palette::GREEN,
        _ => palette::GREEN,
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: palette::TEXT_STRONG,
        border: Border {
            color: palette::GREEN,
            width: 1.0,
            radius: 5.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn tab_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = match status {
            button::Status::Hovered if !active => palette::ROW_HOVER,
            _ if active => palette::TAB_ACTIVE,
            _ => Color::TRANSPARENT,
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if active {
                palette::TEXT_STRONG
            } else {
                palette::SECONDARY
            },
            border: Border::default(),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn tree_row(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = match status {
            button::Status::Hovered => Some(Background::Color(palette::ROW_HOVER)),
            _ if selected => Some(Background::Color(palette::ROW_SELECTED)),
            _ => None,
        };
        button::Style {
            background,
            text_color: if selected {
                palette::TEXT_STRONG
            } else {
                palette::TEXT
            },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 4.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn nav_tab(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = match status {
            button::Status::Hovered if !active => palette::ROW_HOVER,
            _ if active => palette::SELECTION,
            _ => Color::TRANSPARENT,
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if active {
                palette::TEXT_STRONG
            } else {
                palette::SECONDARY
            },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 4.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn console_tab(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = match status {
            button::Status::Hovered if !active => palette::ROW_HOVER,
            _ => Color::TRANSPARENT,
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if active {
                palette::TEXT_STRONG
            } else {
                palette::SECONDARY
            },
            border: Border::default(),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn close_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => palette::ROW_SELECTED,
        _ => Color::TRANSPARENT,
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: palette::SECONDARY,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 3.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn editor(_theme: &Theme, _status: text_editor::Status) -> text_editor::Style {
    text_editor::Style {
        background: Background::Color(palette::EDITOR),
        border: Border::default(),
        placeholder: palette::TERTIARY,
        value: palette::TEXT,
        selection: palette::SELECTION,
    }
}

pub fn text_field(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border = match status {
        text_input::Status::Focused { .. } => palette::ACCENT,
        text_input::Status::Hovered => palette::BORDER,
        _ => palette::BORDER_SOFT,
    };
    text_input::Style {
        background: Background::Color(palette::FIELD),
        border: Border {
            color: border,
            width: 1.0,
            radius: 5.0.into(),
        },
        icon: palette::SECONDARY,
        placeholder: palette::TERTIARY,
        value: palette::TEXT,
        selection: palette::SELECTION,
    }
}

pub fn severity_color(severity: lxcode_core::build::Severity) -> Color {
    use lxcode_core::build::Severity;
    match severity {
        Severity::Error => palette::RED,
        Severity::Warning => palette::YELLOW,
        Severity::Success => palette::GREEN_BRIGHT,
        Severity::Command => palette::ACCENT,
        Severity::Info => palette::SECONDARY,
    }
}
