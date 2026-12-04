use ratatui::style::Color;
use serde::Deserialize;
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ThemePalette {
    pub name: String,
    pub bg: Color,
    pub fg: Color,
    pub accent: Color,
    pub highlight: Color,
    pub muted: Color,
    pub ok: Color,
    pub warn: Color,
    pub err: Color,
}

#[derive(Debug, Deserialize)]
struct ColorsToml {
    colors: Option<ColorsSection>,
}

#[derive(Debug, Deserialize)]
struct ColorsSection {
    background: Option<String>,
    foreground: Option<String>,
    normal: Option<NormalColors>,
}

#[derive(Debug, Deserialize)]
struct NormalColors {
    black: Option<String>,
    red: Option<String>,
    green: Option<String>,
    yellow: Option<String>,
    blue: Option<String>,
    cyan: Option<String>,
}

impl Default for ThemePalette {
    fn default() -> Self {
        Self {
            name: "chelipeds".to_string(),
            bg: Color::Rgb(0x1A, 0x14, 0x10),
            fg: Color::Rgb(0xA8, 0xD8, 0xEA),
            accent: Color::Rgb(0x00, 0xA8, 0xE8),
            highlight: Color::Rgb(0x48, 0xCA, 0xE4),
            muted: Color::Rgb(0x6E, 0x64, 0x5A),
            ok: Color::Rgb(0x6A, 0x9E, 0x8A),
            warn: Color::Rgb(0xD4, 0xA5, 0x74),
            err: Color::Rgb(0xC7, 0x5B, 0x3A),
        }
    }
}

impl ThemePalette {
    pub fn load() -> Self {
        let mut palette = Self::default();
        let home = match env::var("HOME") {
            Ok(h) => PathBuf::from(h),
            Err(_) => return palette,
        };

        let current_dir = home.join(".config/chelipeds/current");
        if let Ok(target) = fs::read_link(&current_dir) {
            if let Some(name) = target.file_name().and_then(|s| s.to_str()) {
                palette.name = name.to_string();
            }
        }

        let colors_path = current_dir.join("colors.toml");
        if let Ok(raw) = fs::read_to_string(&colors_path) {
            if let Ok(parsed) = toml::from_str::<ColorsToml>(&raw) {
                if let Some(colors) = parsed.colors {
                    if let Some(c) = colors.background.as_deref().and_then(parse_hex) {
                        palette.bg = c;
                    }
                    if let Some(c) = colors.foreground.as_deref().and_then(parse_hex) {
                        palette.fg = c;
                    }
                    if let Some(norm) = colors.normal {
                        if let Some(c) = norm.blue.as_deref().and_then(parse_hex) {
                            palette.accent = c;
                        }
                        if let Some(c) = norm.cyan.as_deref().and_then(parse_hex) {
                            palette.highlight = c;
                        }
                        if let Some(c) = norm.black.as_deref().and_then(parse_hex) {
                            palette.muted = c;
                        }
                        if let Some(c) = norm.green.as_deref().and_then(parse_hex) {
                            palette.ok = c;
                        }
                        if let Some(c) = norm.yellow.as_deref().and_then(parse_hex) {
                            palette.warn = c;
                        }
                        if let Some(c) = norm.red.as_deref().and_then(parse_hex) {
                            palette.err = c;
                        }
                    }
                }
            }
        }

        palette
    }
}

pub fn parse_hex(hex: &str) -> Option<Color> {
    let s = hex.trim().strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some(Color::Rgb(r, g, b))
}
