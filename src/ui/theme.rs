use crate::domain::config::AppTheme;
use gpui::{rgb, Hsla};

#[derive(Clone, Copy)]
pub struct ThemeColors {
    pub bg: Hsla,
    pub sidebar_bg: Hsla,
    pub surface: Hsla,
    pub surface_hover: Hsla,
    pub surface_elevated: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub text_muted: Hsla,
    pub accent: Hsla,
    pub accent_text: Hsla,
    pub safe: Hsla,
    pub moderate: Hsla,
    pub risky: Hsla,
    pub info: Hsla,
    pub danger_bg: Hsla,
    pub success_bg: Hsla,
}

impl ThemeColors {
    pub fn from_theme(theme: AppTheme) -> Self {
        match theme {
            AppTheme::Dark => Self {
                bg: rgb(0x141416).into(),
                sidebar_bg: rgb(0x1a1a1d).into(),
                surface: rgb(0x202024).into(),
                surface_hover: rgb(0x28282d).into(),
                surface_elevated: rgb(0x2c2c32).into(),
                border: rgb(0x323238).into(),
                text: rgb(0xf4f4f5).into(),
                text_muted: rgb(0xa1a1aa).into(),
                accent: rgb(0xebc15e).into(), // optimizerDuck signature duck gold
                accent_text: rgb(0x141416).into(),
                safe: rgb(0x4ade80).into(),
                moderate: rgb(0xfbbf24).into(),
                risky: rgb(0xf87171).into(),
                info: rgb(0x60a5fa).into(),
                danger_bg: rgb(0x3f1d1d).into(),
                success_bg: rgb(0x163826).into(),
            },
            AppTheme::Light => Self {
                bg: rgb(0xf5f5f7).into(),
                sidebar_bg: rgb(0xebebef).into(),
                surface: rgb(0xffffff).into(),
                surface_hover: rgb(0xf0f0f3).into(),
                surface_elevated: rgb(0xe4e4e7).into(),
                border: rgb(0xd4d4d8).into(),
                text: rgb(0x18181b).into(),
                text_muted: rgb(0x52525b).into(),
                accent: rgb(0xd49b24).into(),
                accent_text: rgb(0xffffff).into(),
                safe: rgb(0x16a34a).into(),
                moderate: rgb(0xd97706).into(),
                risky: rgb(0xdc2626).into(),
                info: rgb(0x2563eb).into(),
                danger_bg: rgb(0xfee2e2).into(),
                success_bg: rgb(0xdcfce7).into(),
            },
        }
    }
}
