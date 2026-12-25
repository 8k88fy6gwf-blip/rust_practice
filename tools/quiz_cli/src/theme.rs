//! Semantic theme tokens with terminal capability tiers:
//! TrueColor, ANSI-256, ANSI-16, and a genuinely color-free NO_COLOR theme.
//!
//! Resolution order (`ColorMode::Auto`): `NO_COLOR` → `COLORTERM` (truecolor) →
//! `TERM` (`256color`) → ANSI-16 baseline. An explicit CLI `--color` mode
//! overrides environment detection. `Theme` only exposes semantic roles; widgets
//! never hard-code palette literals.

use ratatui::style::{Color, Modifier, Style};

/// Requested color capability (usually from `--color`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    Auto,
    Always,
    Never,
    TrueColor,
    Ansi256,
    Ansi16,
}

impl ColorMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(ColorMode::Auto),
            "always" | "force" | "yes" => Some(ColorMode::Always),
            "never" | "no" | "none" | "no-color" | "nocolor" => Some(ColorMode::Never),
            "truecolor" | "24bit" | "rgb" => Some(ColorMode::TrueColor),
            "256" | "256color" | "ansi256" => Some(ColorMode::Ansi256),
            "16" | "16color" | "ansi" | "ansi16" => Some(ColorMode::Ansi16),
            _ => None,
        }
    }
}

/// Semantic role palette used by every widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub name: &'static str,
    pub colorized: bool,
    pub brand: Color,
    pub accent: Color,
    pub text: Color,
    pub muted: Color,
    pub border: Color,
    pub border_focus: Color,
    pub answer: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub info: Color,
    pub bookmark: Color,
    pub team_a: Color,
    pub team_b: Color,
    /// Elevated surface background for modals (None = terminal background).
    pub overlay_bg: Option<Color>,
}

impl Theme {
    /// High-contrast TrueColor palette (readable on modern dark terminals; primary
    /// text uses `Color::Reset` so it follows the terminal foreground).
    pub const fn true_color() -> Self {
        Self {
            name: "truecolor",
            colorized: true,
            brand: Color::Rgb(125, 207, 255),
            accent: Color::Rgb(187, 154, 247),
            text: Color::Reset,
            muted: Color::Rgb(148, 163, 184),
            border: Color::Rgb(71, 85, 105),
            border_focus: Color::Rgb(125, 207, 255),
            answer: Color::Rgb(158, 255, 190),
            success: Color::Rgb(115, 218, 158),
            warning: Color::Rgb(240, 198, 116),
            danger: Color::Rgb(247, 118, 142),
            info: Color::Rgb(125, 207, 255),
            bookmark: Color::Rgb(255, 214, 102),
            team_a: Color::Rgb(122, 162, 247),
            team_b: Color::Rgb(255, 137, 214),
            overlay_bg: Some(Color::Rgb(30, 36, 56)),
        }
    }

    /// 256-color indexed fallback.
    pub const fn ansi_256() -> Self {
        Self {
            name: "ansi256",
            colorized: true,
            brand: Color::Indexed(117),
            accent: Color::Indexed(141),
            text: Color::Reset,
            muted: Color::Indexed(244),
            border: Color::Indexed(240),
            border_focus: Color::Indexed(117),
            answer: Color::Indexed(121),
            success: Color::Indexed(114),
            warning: Color::Indexed(221),
            danger: Color::Indexed(210),
            info: Color::Indexed(117),
            bookmark: Color::Indexed(221),
            team_a: Color::Indexed(111),
            team_b: Color::Indexed(213),
            overlay_bg: Some(Color::Indexed(235)),
        }
    }

    /// Named ANSI-16 baseline (follows the user's terminal palette; SSH-safe).
    pub const fn ansi_16() -> Self {
        Self {
            name: "ansi16",
            colorized: true,
            brand: Color::Cyan,
            accent: Color::Magenta,
            text: Color::Reset,
            muted: Color::DarkGray,
            border: Color::DarkGray,
            border_focus: Color::Cyan,
            answer: Color::Green,
            success: Color::Green,
            warning: Color::Yellow,
            danger: Color::Red,
            info: Color::Cyan,
            bookmark: Color::Yellow,
            team_a: Color::Cyan,
            team_b: Color::Magenta,
            overlay_bg: None,
        }
    }

    /// Genuinely color-free theme: Reset everywhere + modifiers for hierarchy.
    /// Active/selected states use REVERSED so no information depends on color.
    pub const fn no_color() -> Self {
        Self {
            name: "no-color",
            colorized: false,
            brand: Color::Reset,
            accent: Color::Reset,
            text: Color::Reset,
            muted: Color::Reset,
            border: Color::Reset,
            border_focus: Color::Reset,
            answer: Color::Reset,
            success: Color::Reset,
            warning: Color::Reset,
            danger: Color::Reset,
            info: Color::Reset,
            bookmark: Color::Reset,
            team_a: Color::Reset,
            team_b: Color::Reset,
            overlay_bg: None,
        }
    }

    pub fn resolve(mode: ColorMode) -> Self {
        Self::resolve_with(mode, |key| std::env::var(key).ok())
    }

    /// Cycle through color capability tiers live inside the TUI.
    pub fn next_tier(&self) -> Self {
        match self.name {
            "truecolor" => Self::ansi_256(),
            "ansi256" => Self::ansi_16(),
            "ansi16" => Self::no_color(),
            _ => Self::true_color(),
        }
    }

    /// Resolve using an injected environment lookup (deterministic for tests).
    pub fn resolve_with<F>(mode: ColorMode, env: F) -> Self
    where
        F: Fn(&str) -> Option<String>,
    {
        match mode {
            ColorMode::Always | ColorMode::TrueColor => Self::true_color(),
            ColorMode::Ansi256 => Self::ansi_256(),
            ColorMode::Ansi16 => Self::ansi_16(),
            ColorMode::Never => Self::no_color(),
            ColorMode::Auto => {
                if env("NO_COLOR").is_some_and(|v| !v.is_empty()) {
                    return Self::no_color();
                }
                if env("TERM").is_some_and(|t| t.eq_ignore_ascii_case("dumb")) {
                    return Self::no_color();
                }
                if env("CLICOLOR_FORCE").is_some_and(|v| v != "0" && !v.is_empty()) {
                    return Self::true_color();
                }
                if let Some(ct) = env("COLORTERM") {
                    let lower = ct.to_ascii_lowercase();
                    if lower.contains("truecolor") || lower.contains("24bit") {
                        return Self::true_color();
                    }
                }
                if env("TERM").is_some_and(|t| t.to_ascii_lowercase().contains("256color")) {
                    return Self::ansi_256();
                }
                Self::ansi_16()
            }
        }
    }

    // ---- semantic style helpers -------------------------------------------------

    pub fn primary(&self) -> Style {
        Style::default().fg(self.text)
    }

    pub fn muted_style(&self) -> Style {
        if self.colorized {
            Style::default().fg(self.muted)
        } else {
            Style::default()
                .fg(Color::Reset)
                .add_modifier(Modifier::DIM)
        }
    }

    pub fn dim_style(&self) -> Style {
        self.muted_style().add_modifier(Modifier::ITALIC)
    }

    pub fn bold(&self, color: Color) -> Style {
        Style::default().fg(color).add_modifier(Modifier::BOLD)
    }

    pub fn fg(&self, color: Color) -> Style {
        Style::default().fg(color)
    }

    /// Filled badge: colored background/black text, or REVERSED+BOLD with no color.
    pub fn badge_style(&self, tone: Color) -> Style {
        if self.colorized {
            Style::default()
                .fg(Color::Black)
                .bg(tone)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(Color::Reset)
                .add_modifier(Modifier::REVERSED | Modifier::BOLD)
        }
    }

    /// Key chip in the footer/help (yellow/amber chip or REVERSED with no color).
    pub fn key_style(&self) -> Style {
        self.badge_style(self.warning)
    }

    /// Selected/active row emphasis (team turn, selected options).
    pub fn active_style(&self, tone: Color) -> Style {
        if self.colorized {
            Style::default().fg(tone).add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(Color::Reset)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
        }
    }

    /// Modal/popup surface style (opaque background in colorized modes).
    pub fn overlay_style(&self) -> Style {
        match self.overlay_bg {
            Some(bg) => Style::default().bg(bg).fg(self.text),
            None => Style::default(),
        }
    }

    /// Success/warning/danger tone selection for percentages.
    pub fn score_tone(&self, percent: f64) -> Color {
        if percent >= 80.0 {
            self.success
        } else if percent >= 50.0 {
            self.warning
        } else {
            self.danger
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env_from(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |key: &str| map.get(key).cloned()
    }

    #[test]
    fn auto_detection_priority() {
        // NO_COLOR wins over truecolor hints.
        let t = Theme::resolve_with(
            ColorMode::Auto,
            env_from(&[("NO_COLOR", "1"), ("COLORTERM", "truecolor")]),
        );
        assert_eq!(t.name, "no-color");
        assert!(!t.colorized);

        let t = Theme::resolve_with(
            ColorMode::Auto,
            env_from(&[("COLORTERM", "truecolor"), ("TERM", "xterm-256color")]),
        );
        assert_eq!(t.name, "truecolor");

        let t = Theme::resolve_with(ColorMode::Auto, env_from(&[("TERM", "screen-256color")]));
        assert_eq!(t.name, "ansi256");

        let t = Theme::resolve_with(ColorMode::Auto, env_from(&[("TERM", "xterm")]));
        assert_eq!(t.name, "ansi16");

        let t = Theme::resolve_with(ColorMode::Auto, env_from(&[("TERM", "dumb")]));
        assert_eq!(t.name, "no-color");

        let t = Theme::resolve_with(ColorMode::Auto, env_from(&[]));
        assert_eq!(t.name, "ansi16");
    }

    #[test]
    fn explicit_cli_mode_overrides_no_color() {
        let t = Theme::resolve_with(ColorMode::TrueColor, env_from(&[("NO_COLOR", "1")]));
        assert_eq!(t.name, "truecolor");
        let t = Theme::resolve_with(ColorMode::Never, env_from(&[("COLORTERM", "truecolor")]));
        assert_eq!(t.name, "no-color");
        let t = Theme::resolve_with(ColorMode::Always, env_from(&[]));
        assert_eq!(t.name, "truecolor");
    }

    #[test]
    fn parse_aliases() {
        assert_eq!(ColorMode::parse("auto"), Some(ColorMode::Auto));
        assert_eq!(ColorMode::parse("ALWAYS"), Some(ColorMode::Always));
        assert_eq!(ColorMode::parse("no-color"), Some(ColorMode::Never));
        assert_eq!(ColorMode::parse("never"), Some(ColorMode::Never));
        assert_eq!(ColorMode::parse("24bit"), Some(ColorMode::TrueColor));
        assert_eq!(ColorMode::parse("256color"), Some(ColorMode::Ansi256));
        assert_eq!(ColorMode::parse("16"), Some(ColorMode::Ansi16));
        assert_eq!(ColorMode::parse("bogus"), None);
    }

    #[test]
    fn no_color_theme_has_no_colors_and_uses_modifiers() {
        let t = Theme::no_color();
        for c in [
            t.brand,
            t.accent,
            t.text,
            t.muted,
            t.border,
            t.border_focus,
            t.answer,
            t.success,
            t.warning,
            t.danger,
            t.info,
            t.bookmark,
            t.team_a,
            t.team_b,
        ] {
            assert_eq!(c, Color::Reset);
        }
        assert_eq!(t.overlay_bg, None);
        let badge = t.badge_style(t.brand);
        assert!(badge.add_modifier.contains(Modifier::REVERSED));
        assert!(badge.add_modifier.contains(Modifier::BOLD));
        assert_eq!(badge.fg, Some(Color::Reset));
        assert_eq!(badge.bg, None);
        let active = t.active_style(t.team_a);
        assert!(active.add_modifier.contains(Modifier::UNDERLINED));
    }

    #[test]
    fn colorized_themes_avoid_reset_for_status_and_use_expected_tiers() {
        let tc = Theme::true_color();
        assert!(matches!(tc.brand, Color::Rgb(..)));
        assert!(tc.badge_style(tc.success).bg.is_some());
        let a256 = Theme::ansi_256();
        assert!(matches!(a256.brand, Color::Indexed(_)));
        let a16 = Theme::ansi_16();
        assert_eq!(a16.brand, Color::Cyan);
        assert_eq!(a16.text, Color::Reset);
        // Score tone thresholds.
        assert_eq!(tc.score_tone(85.0), tc.success);
        assert_eq!(tc.score_tone(60.0), tc.warning);
        assert_eq!(tc.score_tone(20.0), tc.danger);
    }

    #[test]
    fn next_tier_cycles_through_all_four() {
        let t0 = Theme::true_color();
        let t1 = t0.next_tier();
        let t2 = t1.next_tier();
        let t3 = t2.next_tier();
        let t4 = t3.next_tier();
        assert_eq!(t0.name, "truecolor");
        assert_eq!(t1.name, "ansi256");
        assert_eq!(t2.name, "ansi16");
        assert_eq!(t3.name, "no-color");
        assert_eq!(t4.name, "truecolor");
    }
}
