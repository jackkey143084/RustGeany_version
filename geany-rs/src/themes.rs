//! Color themes and their palettes.

use egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Theme {
    Dark,
    Light,
    Monokai,
    Dracula,
    Nord,
    Gruvbox,
}

impl Theme {
    pub fn all() -> Vec<Theme> {
        vec![
            Theme::Dark,
            Theme::Light,
            Theme::Monokai,
            Theme::Dracula,
            Theme::Nord,
            Theme::Gruvbox,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            Theme::Dark => "Dark",
            Theme::Light => "Light",
            Theme::Monokai => "Monokai",
            Theme::Dracula => "Dracula",
            Theme::Nord => "Nord",
            Theme::Gruvbox => "Gruvbox",
        }
    }

    pub fn is_dark(&self) -> bool {
        !matches!(self, Theme::Light)
    }
}

#[derive(Debug, Clone)]
pub struct ThemeColors {
    pub bg: Color32,
    pub fg: Color32,
    pub selection: Color32,
    pub line_highlight: Color32,
    pub keyword: Color32,
    pub string: Color32,
    pub comment: Color32,
    pub number: Color32,
    pub function: Color32,
    pub type_name: Color32,
    pub bracket_match: Color32,
    pub folding_bg: Color32,
    pub ui_accent: Color32,
}

impl ThemeColors {
    pub fn from_theme(theme: Theme) -> Self {
        match theme {
            Theme::Dark => Self {
                bg: Color32::from_rgb(30, 30, 30),
                fg: Color32::WHITE,
                selection: Color32::from_rgb(50, 60, 80),
                line_highlight: Color32::from_rgb(40, 40, 40),
                keyword: Color32::from_rgb(86, 156, 214),
                string: Color32::from_rgb(206, 145, 120),
                comment: Color32::from_rgb(106, 153, 85),
                number: Color32::from_rgb(181, 206, 168),
                function: Color32::from_rgb(220, 220, 170),
                type_name: Color32::from_rgb(78, 201, 176),
                bracket_match: Color32::from_rgb(255, 255, 0),
                folding_bg: Color32::from_rgb(45, 45, 45),
                ui_accent: Color32::from_rgb(80, 140, 200),
            },
            Theme::Light => Self {
                bg: Color32::WHITE,
                fg: Color32::BLACK,
                selection: Color32::from_rgb(200, 220, 255),
                line_highlight: Color32::from_rgb(245, 245, 245),
                keyword: Color32::from_rgb(0, 0, 200),
                string: Color32::from_rgb(140, 0, 0),
                comment: Color32::from_rgb(0, 128, 0),
                number: Color32::from_rgb(0, 0, 200),
                function: Color32::from_rgb(180, 100, 0),
                type_name: Color32::from_rgb(100, 0, 150),
                bracket_match: Color32::from_rgb(255, 200, 0),
                folding_bg: Color32::from_rgb(240, 240, 240),
                ui_accent: Color32::from_rgb(0, 100, 200),
            },
            Theme::Monokai => Self {
                bg: Color32::from_rgb(39, 40, 34),
                fg: Color32::from_rgb(248, 248, 242),
                selection: Color32::from_rgb(102, 102, 102),
                line_highlight: Color32::from_rgb(50, 52, 48),
                keyword: Color32::from_rgb(249, 38, 114),
                string: Color32::from_rgb(230, 219, 116),
                comment: Color32::from_rgb(117, 113, 94),
                number: Color32::from_rgb(174, 129, 255),
                function: Color32::from_rgb(166, 226, 46),
                type_name: Color32::from_rgb(102, 217, 239),
                bracket_match: Color32::from_rgb(255, 255, 0),
                folding_bg: Color32::from_rgb(55, 57, 50),
                ui_accent: Color32::from_rgb(249, 38, 114),
            },
            Theme::Dracula => Self {
                bg: Color32::from_rgb(40, 42, 54),
                fg: Color32::from_rgb(248, 248, 242),
                selection: Color32::from_rgb(68, 71, 90),
                line_highlight: Color32::from_rgb(50, 52, 66),
                keyword: Color32::from_rgb(189, 147, 249),
                string: Color32::from_rgb(255, 121, 198),
                comment: Color32::from_rgb(98, 114, 164),
                number: Color32::from_rgb(139, 233, 253),
                function: Color32::from_rgb(80, 250, 180),
                type_name: Color32::from_rgb(241, 250, 140),
                bracket_match: Color32::from_rgb(255, 255, 0),
                folding_bg: Color32::from_rgb(55, 57, 74),
                ui_accent: Color32::from_rgb(189, 147, 249),
            },
            Theme::Nord => Self {
                bg: Color32::from_rgb(46, 52, 64),
                fg: Color32::from_rgb(216, 222, 233),
                selection: Color32::from_rgb(67, 76, 94),
                line_highlight: Color32::from_rgb(56, 62, 74),
                keyword: Color32::from_rgb(136, 192, 208),
                string: Color32::from_rgb(163, 190, 140),
                comment: Color32::from_rgb(143, 153, 168),
                number: Color32::from_rgb(208, 135, 112),
                function: Color32::from_rgb(235, 203, 139),
                type_name: Color32::from_rgb(129, 161, 193),
                bracket_match: Color32::from_rgb(255, 255, 0),
                folding_bg: Color32::from_rgb(61, 69, 84),
                ui_accent: Color32::from_rgb(136, 192, 208),
            },
            Theme::Gruvbox => Self {
                bg: Color32::from_rgb(40, 40, 40),
                fg: Color32::from_rgb(235, 219, 178),
                selection: Color32::from_rgb(80, 73, 69),
                line_highlight: Color32::from_rgb(50, 48, 45),
                keyword: Color32::from_rgb(204, 153, 102),
                string: Color32::from_rgb(213, 175, 131),
                comment: Color32::from_rgb(147, 140, 123),
                number: Color32::from_rgb(189, 174, 142),
                function: Color32::from_rgb(230, 193, 122),
                type_name: Color32::from_rgb(197, 134, 192),
                bracket_match: Color32::from_rgb(255, 255, 0),
                folding_bg: Color32::from_rgb(55, 53, 50),
                ui_accent: Color32::from_rgb(204, 153, 102),
            },
        }
    }
}
