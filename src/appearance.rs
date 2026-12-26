use crate::store::Appearance;
use egui::*;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub selected: Color32,
    pub hovered: Color32,
    pub warning: Color32,
}

impl Palette {
    pub const DARK: Self = Self {
        bg: Color32::from_rgb(16, 20, 25),
        panel: Color32::from_rgb(21, 26, 32),
        card: Color32::from_rgb(26, 32, 39),
        line: Color32::from_rgb(43, 51, 60),
        text: Color32::from_rgb(231, 237, 241),
        muted: Color32::from_rgb(133, 149, 160),
        accent: Color32::from_rgb(128, 226, 193),
        on_accent: Color32::from_rgb(16, 20, 25),
        selected: Color32::from_rgb(35, 53, 52),
        hovered: Color32::from_rgb(43, 58, 62),
        warning: Color32::from_rgb(244, 168, 142),
    };
    pub const LIGHT: Self = Self {
        bg: Color32::from_rgb(243, 247, 246),
        panel: Color32::from_rgb(255, 255, 255),
        card: Color32::from_rgb(255, 255, 255),
        line: Color32::from_rgb(209, 220, 216),
        text: Color32::from_rgb(28, 44, 47),
        muted: Color32::from_rgb(82, 103, 108),
        accent: Color32::from_rgb(20, 112, 86),
        on_accent: Color32::WHITE,
        selected: Color32::from_rgb(221, 239, 232),
        hovered: Color32::from_rgb(231, 240, 236),
        warning: Color32::from_rgb(163, 60, 32),
    };
    pub fn current(ctx: &Context) -> Self {
        match ctx.theme() {
            Theme::Light => Self::LIGHT,
            Theme::Dark => Self::DARK,
        }
    }
}

impl Appearance {
    pub fn apply(self, ctx: &Context) {
        let (preference, window_theme) = match self {
            Self::Automatic => (ThemePreference::System, SystemTheme::SystemDefault),
            Self::Light => (ThemePreference::Light, SystemTheme::Light),
            Self::Dark => (ThemePreference::Dark, SystemTheme::Dark),
        };
        ctx.set_theme(preference);
        ctx.send_viewport_cmd(ViewportCommand::SetTheme(window_theme));
        ctx.request_repaint();
    }
}

pub fn configure(ctx: &Context, preference: Appearance) {
    for (theme, colors) in [(Theme::Dark, Palette::DARK), (Theme::Light, Palette::LIGHT)] {
        let mut visuals = match theme {
            Theme::Dark => Visuals::dark(),
            Theme::Light => Visuals::light(),
        };
        visuals.panel_fill = colors.bg;
        visuals.window_fill = colors.panel;
        visuals.extreme_bg_color = colors.bg;
        visuals.faint_bg_color = colors.hovered;
        visuals.window_stroke = Stroke::new(1_f32, colors.line);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, colors.line);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1_f32, colors.muted);
        visuals.widgets.inactive.bg_fill = colors.card;
        visuals.widgets.inactive.weak_bg_fill = colors.card;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1_f32, colors.line);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1_f32, colors.text);
        visuals.widgets.hovered.bg_fill = colors.hovered;
        visuals.widgets.hovered.weak_bg_fill = colors.hovered;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1_f32, colors.accent.gamma_multiply(0.5));
        visuals.widgets.hovered.fg_stroke = Stroke::new(1_f32, colors.text);
        visuals.widgets.active.bg_fill = colors.selected;
        visuals.widgets.active.weak_bg_fill = colors.selected;
        visuals.widgets.active.bg_stroke = Stroke::new(1_f32, colors.accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1_f32, colors.text);
        visuals.selection.bg_fill = colors.selected;
        visuals.selection.stroke = Stroke::new(1_f32, colors.accent);
        visuals.hyperlink_color = colors.accent;
        visuals.warn_fg_color = colors.warning;
        visuals.override_text_color = Some(colors.text);
        visuals.window_corner_radius = CornerRadius::same(12);
        ctx.set_visuals_of(theme, visuals);
    }
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(10., 10.);
        style.spacing.button_padding = vec2(14., 9.);
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(14.));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(13.));
    });
    preference.apply(ctx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_follows_live_system_changes_and_manual_choices_stay_fixed() {
        let ctx = Context::default();
        configure(&ctx, Appearance::Automatic);
        for (choice, system, expected) in [
            (Appearance::Automatic, Theme::Light, Theme::Light),
            (Appearance::Automatic, Theme::Dark, Theme::Dark),
            (Appearance::Light, Theme::Dark, Theme::Light),
            (Appearance::Light, Theme::Light, Theme::Light),
            (Appearance::Dark, Theme::Light, Theme::Dark),
            (Appearance::Dark, Theme::Dark, Theme::Dark),
            (Appearance::Automatic, Theme::Light, Theme::Light),
        ] {
            choice.apply(&ctx);
            let _ = ctx.run(
                RawInput {
                    system_theme: Some(system),
                    ..Default::default()
                },
                |ctx| {
                    assert_eq!(ctx.theme(), expected);
                    let colors = Palette::current(ctx);
                    assert_eq!(ctx.style().visuals.dark_mode, expected == Theme::Dark);
                    assert_eq!(ctx.style().visuals.panel_fill, colors.bg);
                    assert_eq!(ctx.style().visuals.override_text_color, Some(colors.text));
                },
            );
        }
    }
}
