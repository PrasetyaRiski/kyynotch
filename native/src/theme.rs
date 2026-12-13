use egui::Color32;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Apple,
    TrueBlack,
    Nord,
    Dracula,
}

pub struct Palette {
    pub bg: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub card: Color32,
    pub card_border: Color32,
    pub track: Color32,
    pub danger: Color32,
}

pub fn palette(theme: Theme) -> Palette {
    match theme {
        Theme::Apple => Palette {
            bg: Color32::from_rgba_unmultiplied(15, 15, 18, 246),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 30),
            text: Color32::from_rgb(255, 255, 255),
            muted: Color32::from_rgb(150, 150, 160),
            accent: Color32::from_rgb(56, 189, 248),
            card: Color32::from_rgba_unmultiplied(255, 255, 255, 12),
            card_border: Color32::from_rgba_unmultiplied(255, 255, 255, 18),
            track: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            danger: Color32::from_rgb(248, 113, 113),
        },
        Theme::TrueBlack => Palette {
            bg: Color32::from_rgba_unmultiplied(0, 0, 0, 250),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            text: Color32::from_rgb(255, 255, 255),
            muted: Color32::from_rgb(140, 140, 148),
            accent: Color32::from_rgb(56, 189, 248),
            card: Color32::from_rgba_unmultiplied(255, 255, 255, 10),
            card_border: Color32::from_rgba_unmultiplied(255, 255, 255, 16),
            track: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            danger: Color32::from_rgb(248, 113, 113),
        },
        Theme::Nord => Palette {
            bg: Color32::from_rgba_unmultiplied(46, 52, 64, 246),
            border: Color32::from_rgba_unmultiplied(136, 192, 208, 64),
            text: Color32::from_rgb(236, 239, 244),
            muted: Color32::from_rgb(156, 168, 184),
            accent: Color32::from_rgb(136, 192, 208),
            card: Color32::from_rgba_unmultiplied(255, 255, 255, 12),
            card_border: Color32::from_rgba_unmultiplied(136, 192, 208, 30),
            track: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            danger: Color32::from_rgb(191, 97, 106),
        },
        Theme::Dracula => Palette {
            bg: Color32::from_rgba_unmultiplied(40, 42, 54, 246),
            border: Color32::from_rgba_unmultiplied(189, 147, 249, 72),
            text: Color32::from_rgb(248, 248, 242),
            muted: Color32::from_rgb(168, 168, 184),
            accent: Color32::from_rgb(189, 147, 249),
            card: Color32::from_rgba_unmultiplied(255, 255, 255, 12),
            card_border: Color32::from_rgba_unmultiplied(189, 147, 249, 34),
            track: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            danger: Color32::from_rgb(255, 85, 85),
        },
    }
}
