//! Settings → Appearance: options that apply to the whole app. Changes show at once, because
//! every screen draws with the active palette (`ui::theme`).
use crate::graphics::renderer::{Rect, Renderer, Weight};
use crate::ui::{
    Action, Ctx, Hit, Key, Screen,
    theme::{self, Accent, Theme, *},
    widgets, zone,
};

const ROW_STEP: f32 = 92.;
const LIST_W: f32 = 1000.;

/// Choices for "Dim the screen", in minutes without input (0 = never).
pub const DIM_CHOICES: [u32; 5] = [0, 5, 15, 30, 60];

pub fn dim_label(minutes: u32) -> String {
    match minutes {
        0 => "Never".to_owned(),
        60 => "After 1 hour".to_owned(),
        m => format!("After {m} minutes"),
    }
}

/// The entry after (or before) `current` in `all`, wrapping round. An unknown `current` counts
/// as the first entry.
fn step<T: Copy + PartialEq>(all: &[T], current: T, forward: bool) -> T {
    let at = all.iter().position(|v| *v == current).unwrap_or(0);
    let next = if forward {
        (at + 1) % all.len()
    } else {
        (at + all.len() - 1) % all.len()
    };
    all[next]
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Row {
    Theme,
    Accent,
    Dim,
    Refresh,
    Text,
    Motion,
}

const ROWS: [Row; 6] = [
    Row::Theme,
    Row::Accent,
    Row::Text,
    Row::Motion,
    Row::Dim,
    Row::Refresh,
];

/// Text size choices: (settings key, label).
const TEXT_SIZES: [(&str, &str); 3] =
    [("small", "Small"), ("normal", "Normal"), ("large", "Large")];

fn text_index(key: &str) -> usize {
    TEXT_SIZES.iter().position(|(k, _)| *k == key).unwrap_or(1)
}

/// Refresh choices: (settings key, label).
const REFRESH: [(&str, &str); 3] = [
    ("fast", "Fast: twice as often"),
    ("normal", "Normal"),
    ("relaxed", "Relaxed: half as often"),
];

fn refresh_index(key: &str) -> usize {
    REFRESH.iter().position(|(k, _)| *k == key).unwrap_or(1)
}

#[derive(Default)]
pub struct Appearance {
    focus: usize,
}

impl Appearance {
    fn change(&self, ctx: &Ctx, forward: bool) -> Action {
        let mut settings = ctx.settings.clone();
        match ROWS[self.focus] {
            Row::Theme => {
                let now = Theme::from_key(&settings.theme);
                settings.theme = step(&Theme::ALL, now, forward).key().to_owned();
            }
            Row::Accent => {
                let now = Accent::from_key(&settings.accent);
                settings.accent = step(&Accent::ALL, now, forward).key().to_owned();
            }
            Row::Dim => {
                settings.dim_after_min = step(&DIM_CHOICES, settings.dim_after_min, forward);
            }
            Row::Text => {
                let at = text_index(&settings.text_size);
                let next = if forward { (at + 1) % 3 } else { (at + 2) % 3 };
                settings.text_size = TEXT_SIZES[next].0.to_owned();
            }
            Row::Motion => settings.reduce_motion = !settings.reduce_motion,
            Row::Refresh => {
                let at = refresh_index(&settings.refresh);
                let next = if forward { (at + 1) % 3 } else { (at + 2) % 3 };
                settings.refresh = REFRESH[next].0.to_owned();
            }
        }
        Action::SaveSettings(Box::new(settings))
    }
}

impl Screen for Appearance {
    fn point(&mut self, hit: Hit, _ctx: &mut Ctx) -> bool {
        if hit.zone == zone::CONTENT {
            self.focus = hit.index.min(ROWS.len() - 1);
            return true;
        }
        false
    }

    fn key(&mut self, key: Key, ctx: &mut Ctx) -> Action {
        if let Some(f) = super::common::list_move(self.focus, ROWS.len(), key) {
            self.focus = f;
            return Action::None;
        }
        match key {
            Key::Back => Action::Pop,
            Key::Left => self.change(ctx, false),
            Key::Right | Key::Ok => self.change(ctx, true),
            _ => Action::None,
        }
    }

    fn draw(&mut self, r: &mut Renderer, ctx: &mut Ctx) {
        let x = CONTENT.x;
        widgets::heading(r, x, TOP, "Appearance");
        widgets::text(
            r,
            x,
            TOP + 86.,
            "Applies to every screen. Left and Right change a choice.",
            BODY,
            Weight::Regular,
            MUTED(),
        );
        let theme_now = Theme::from_key(&ctx.settings.theme);
        let accent_now = Accent::from_key(&ctx.settings.accent);
        let dim_now = ctx.settings.dim_after_min;
        let top = 190.;
        for (i, row) in ROWS.iter().enumerate() {
            let rect = Rect::new(x, top + i as f32 * ROW_STEP, LIST_W, ROW_STEP - 14.);
            crate::ui::hit(rect, zone::CONTENT, i);
            widgets::row(r, rect, self.focus == i);
            let (icon, title, value) = match row {
                Row::Theme => ("sparkles-outline", "Theme", theme_now.name().to_owned()),
                Row::Accent => (
                    "flash-outline",
                    "Accent colour",
                    accent_now.name().to_owned(),
                ),
                Row::Text => (
                    "create-outline",
                    "Text size",
                    TEXT_SIZES[text_index(&ctx.settings.text_size)].1.to_owned(),
                ),
                Row::Motion => (
                    "play",
                    "Animations",
                    if ctx.settings.reduce_motion {
                        "Off"
                    } else {
                        "On"
                    }
                    .to_owned(),
                ),
                Row::Dim => ("time-outline", "Dim the screen", dim_label(dim_now)),
                Row::Refresh => (
                    "refresh-outline",
                    "Refresh rate",
                    REFRESH[refresh_index(&ctx.settings.refresh)].1.to_owned(),
                ),
            };
            ctx.icons.draw(
                r,
                icon,
                Rect::new(rect.x + 30., rect.y + 17., 44., 44.),
                TEXT(),
            );
            widgets::text(
                r,
                rect.x + 100.,
                rect.y + 20.,
                title,
                H2,
                Weight::Semibold,
                TEXT(),
            );
            let width = r.measure(&value, BODY, Weight::Semibold);
            widgets::text(
                r,
                rect.right() - 40. - width,
                rect.y + 22.,
                &value,
                BODY,
                Weight::Semibold,
                ACCENT(),
            );
        }

        // Accent swatches, so the colours can be compared at a glance.
        let swatch_y = top + ROWS.len() as f32 * ROW_STEP + 4.;
        widgets::text(
            r,
            x,
            swatch_y,
            "Accent colours",
            BODY,
            Weight::Semibold,
            TEXT(),
        );
        for (i, accent) in Accent::ALL.iter().enumerate() {
            let rect = Rect::new(x + i as f32 * 72., swatch_y + 52., 48., 48.);
            r.rounded(rect, 24., theme::accent_of(theme_now, *accent));
            if *accent == accent_now {
                r.border(rect.inset(-6.), 30., 3., FOCUS());
            }
        }

        // Beside the list: what the highlighted option does.
        let panel_x = x + LIST_W + 60.;
        let panel = Rect::new(panel_x, top, CONTENT.right() - panel_x, 640.);
        r.gradient(panel, RADIUS, CARD_TOP(), CARD_BOTTOM());
        let (head, body) = match ROWS[self.focus] {
            Row::Theme => ("Theme", theme_now.about()),
            Row::Accent => (
                "Accent colour",
                "The colour of highlights, progress bars and switched-on states. \"Theme's own\" uses the colour that goes with the theme.",
            ),
            Row::Text => (
                "Text size",
                "Scales every label on every screen. Large is easier to read from the sofa; very long names may be shortened more. Small fits more.",
            ),
            Row::Motion => (
                "Animations",
                "Screens and menus slide in, lists scroll smoothly, the highlight glides and posters fade in. Turn it off if you prefer things to jump straight into place, or if an older TV feels slow.",
            ),
            Row::Refresh => (
                "Refresh rate",
                "How often every screen asks its app for new numbers. Fast keeps queues and speeds livelier but loads your servers and the TV more; Relaxed does the opposite.",
            ),
            Row::Dim => (
                "Dim the screen",
                "After this long without a key press or pointer move, the screen fades to a dim level so a dashboard left on does not burn in. Any key brings it back. Useful on OLED TVs.",
            ),
        };
        widgets::text(
            r,
            panel.x + 40.,
            panel.y + 36.,
            head,
            H2,
            Weight::Semibold,
            TEXT(),
        );
        widgets::paragraph(
            r,
            panel.x + 40.,
            panel.y + 100.,
            body,
            BODY,
            MUTED(),
            panel.w - 80.,
            8,
        );
        widgets::text(
            r,
            panel.x + 40.,
            panel.bottom() - 60.,
            "Back returns to Settings.",
            SMALL,
            Weight::Regular,
            FAINT(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_wraps_in_both_directions() {
        assert_eq!(step(&DIM_CHOICES, 0, false), 60);
        assert_eq!(step(&DIM_CHOICES, 60, true), 0);
        assert_eq!(step(&DIM_CHOICES, 15, true), 30);
        // A value that is not on the list (an edited file) starts again from the first entry.
        assert_eq!(step(&DIM_CHOICES, 7, true), 5);
    }

    #[test]
    fn dim_labels_read_naturally() {
        assert_eq!(dim_label(0), "Never");
        assert_eq!(dim_label(15), "After 15 minutes");
        assert_eq!(dim_label(60), "After 1 hour");
    }
}
