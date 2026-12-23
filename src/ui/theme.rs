//! Colours (switchable at run time), sizes and layout constants (logical 1920×1080 pixels).
use crate::graphics::renderer::{Color, Rect};

/// The looks BrewDash can wear. Every colour on screen comes from the active palette below, so
/// switching is instant and needs no restart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Midnight,
    OledBlack,
    HighContrast,
    Warm,
}

impl Theme {
    pub const ALL: [Theme; 4] = [
        Theme::Midnight,
        Theme::OledBlack,
        Theme::HighContrast,
        Theme::Warm,
    ];

    /// The value stored in `settings.json`.
    pub fn key(self) -> &'static str {
        match self {
            Theme::Midnight => "midnight",
            Theme::OledBlack => "oled",
            Theme::HighContrast => "contrast",
            Theme::Warm => "warm",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Theme::Midnight => "Midnight",
            Theme::OledBlack => "OLED black",
            Theme::HighContrast => "High contrast",
            Theme::Warm => "Warm",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Theme::Midnight => "The default: deep blue-grey with teal cards.",
            Theme::OledBlack => {
                "Pure black background and flat, dark cards. Best on OLED TVs: black pixels are off."
            }
            Theme::HighContrast => {
                "Black and white with brighter greys and a yellow focus ring, for readability from the sofa."
            }
            Theme::Warm => {
                "Brown-black with cream text and a gold accent, easier on the eyes at night."
            }
        }
    }

    /// Unknown or empty values give the default theme, so an old or edited file still loads.
    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|t| t.key() == key.trim())
            .unwrap_or_default()
    }
}

/// The accent colour (highlights, progress bars, "on" states). `Auto` uses the theme's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accent {
    #[default]
    Auto,
    Green,
    Blue,
    Purple,
    Pink,
    Amber,
    Teal,
}

impl Accent {
    pub const ALL: [Accent; 7] = [
        Accent::Auto,
        Accent::Green,
        Accent::Blue,
        Accent::Purple,
        Accent::Pink,
        Accent::Amber,
        Accent::Teal,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Accent::Auto => "auto",
            Accent::Green => "green",
            Accent::Blue => "blue",
            Accent::Purple => "purple",
            Accent::Pink => "pink",
            Accent::Amber => "amber",
            Accent::Teal => "teal",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Accent::Auto => "Theme's own",
            Accent::Green => "Green",
            Accent::Blue => "Blue",
            Accent::Purple => "Purple",
            Accent::Pink => "Pink",
            Accent::Amber => "Amber",
            Accent::Teal => "Teal",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|a| a.key() == key.trim())
            .unwrap_or_default()
    }

    /// The colour, or `None` for `Auto`.
    pub fn color(self) -> Option<Color> {
        Some(Color::rgb(match self {
            Accent::Auto => return None,
            Accent::Green => 0x5fd38d,
            Accent::Blue => 0x5aa9ff,
            Accent::Purple => 0xa78bfa,
            Accent::Pink => 0xf472b6,
            Accent::Amber => 0xf5b84b,
            Accent::Teal => 0x2dd4bf,
        }))
    }
}

/// The accent a swatch shows for `accent` under `theme`.
pub fn accent_of(theme: Theme, accent: Accent) -> Color {
    Palette::of(theme, accent).accent
}

/// Every colour the screens use.
#[derive(Clone, Copy)]
struct Palette {
    bg: Color,
    rail: Color,
    card_top: Color,
    card_bottom: Color,
    panel: Color,
    panel_hi: Color,
    text: Color,
    muted: Color,
    faint: Color,
    accent: Color,
    orange: Color,
    red: Color,
    blue: Color,
    track: Color,
    focus: Color,
}

impl Palette {
    const MIDNIGHT: Self = Self {
        bg: Color::rgb(0x0f1115),
        rail: Color::rgb(0x15181d),
        card_top: Color::rgb(0x1c3240),
        card_bottom: Color::rgb(0x191d24),
        panel: Color::rgb(0x1b1f26),
        panel_hi: Color::rgb(0x262c35),
        text: Color::rgb(0xffffff),
        muted: Color::rgb(0x9aa4ae),
        faint: Color::rgb(0x5d6670),
        accent: Color::rgb(0x5fd38d),
        orange: Color::rgb(0xf0a53a),
        red: Color::rgb(0xe5534b),
        blue: Color::rgb(0x58a6ff),
        track: Color::rgb(0x3a424c),
        focus: Color::rgb(0xffffff),
    };

    const OLED: Self = Self {
        bg: Color::rgb(0x000000),
        rail: Color::rgb(0x000000),
        card_top: Color::rgb(0x101316),
        card_bottom: Color::rgb(0x101316),
        panel: Color::rgb(0x0d0f12),
        panel_hi: Color::rgb(0x1d2126),
        text: Color::rgb(0xe8eaed),
        muted: Color::rgb(0x8c96a0),
        faint: Color::rgb(0x555d66),
        track: Color::rgb(0x2a3036),
        ..Self::MIDNIGHT
    };

    const CONTRAST: Self = Self {
        bg: Color::rgb(0x000000),
        rail: Color::rgb(0x000000),
        card_top: Color::rgb(0x0b0b0b),
        card_bottom: Color::rgb(0x0b0b0b),
        panel: Color::rgb(0x121212),
        panel_hi: Color::rgb(0x2e2e2e),
        text: Color::rgb(0xffffff),
        muted: Color::rgb(0xd2d6da),
        faint: Color::rgb(0xa2a8ae),
        accent: Color::rgb(0x7ee8a2),
        orange: Color::rgb(0xffb84d),
        red: Color::rgb(0xff6b61),
        blue: Color::rgb(0x7bb8ff),
        track: Color::rgb(0x50555b),
        focus: Color::rgb(0xffd400),
    };

    const WARM: Self = Self {
        bg: Color::rgb(0x14100d),
        rail: Color::rgb(0x1a1511),
        card_top: Color::rgb(0x3a2a1c),
        card_bottom: Color::rgb(0x211a14),
        panel: Color::rgb(0x241d17),
        panel_hi: Color::rgb(0x33291f),
        text: Color::rgb(0xfff8ef),
        muted: Color::rgb(0xb3a495),
        faint: Color::rgb(0x6f6458),
        accent: Color::rgb(0xe6b450),
        track: Color::rgb(0x4a3f33),
        ..Self::MIDNIGHT
    };

    fn of(theme: Theme, accent: Accent) -> Self {
        let mut palette = match theme {
            Theme::Midnight => Self::MIDNIGHT,
            Theme::OledBlack => Self::OLED,
            Theme::HighContrast => Self::CONTRAST,
            Theme::Warm => Self::WARM,
        };
        if let Some(color) = accent.color() {
            palette.accent = color;
        }
        palette
    }
}

thread_local! {
    // Only the thread that draws reads this; other threads (and tests) see the default theme.
    static CURRENT: std::cell::Cell<Palette> = const { std::cell::Cell::new(Palette::MIDNIGHT) };
}

/// Makes `theme` and `accent` the colours every screen draws with, from the next frame on.
pub fn apply(theme: Theme, accent: Accent) {
    CURRENT.set(Palette::of(theme, accent));
}

/// The same from the values stored in the settings file.
pub fn apply_keys(theme: &str, accent: &str) {
    apply(Theme::from_key(theme), Accent::from_key(accent));
}

// One function per colour, named like the constants they replaced so call sites stay readable.
macro_rules! colours {
    ($($name:ident => $field:ident),* $(,)?) => {$(
        #[allow(non_snake_case)]
        #[inline]
        pub fn $name() -> Color {
            CURRENT.with(|c| c.get().$field)
        }
    )*};
}

colours! {
    BG => bg, RAIL => rail, CARD_TOP => card_top, CARD_BOTTOM => card_bottom,
    PANEL => panel, PANEL_HI => panel_hi, TEXT => text, MUTED => muted, FAINT => faint,
    ACCENT => accent, ORANGE => orange, RED => red, BLUE => blue, TRACK => track,
    FOCUS => focus,
}

/// Tint for posters and logos: pictures keep their own colours whatever the theme.
pub const PICTURE: Color = Color::rgb(0xffffff);

/// The active palette as CSS variables, so the phone pages wear the TV's theme.
pub fn css(theme: &str, accent: &str) -> String {
    let p = Palette::of(Theme::from_key(theme), Accent::from_key(accent));
    let hex = |c: Color| {
        let b = |v: f32| (v * 255.).round() as u8;
        format!("#{:02x}{:02x}{:02x}", b(c.0), b(c.1), b(c.2))
    };
    [
        ("bg", p.bg),
        ("card", p.panel),
        ("hi", p.panel_hi),
        ("top", p.card_top),
        ("bottom", p.card_bottom),
        ("line", p.track),
        ("text", p.text),
        ("muted", p.muted),
        ("accent", p.accent),
        ("red", p.red),
    ]
    .iter()
    .map(|(name, c)| format!("--{name}:{};", hex(*c)))
    .collect()
}

pub const RAIL_W: f32 = 120.;
pub const RAIL_OPEN_W: f32 = 330.;
pub const MARGIN: f32 = 56.;
/// The area screens draw into, right of the rail.
pub const CONTENT: Rect = Rect::new(RAIL_W + 40., 0., 1920. - RAIL_W - 40. - MARGIN, 1080.);
pub const TOP: f32 = 48.;
/// Screens (not the rail or pop-ups) are drawn this much higher than their layout, so titles
/// sit nearer the top edge; lists that reach the bottom grow by the same amount.
pub const LIFT: f32 = 28.;
/// The shade behind pop-ups: taller than the screen, because pop-ups slide a little.
pub const SHADE: Rect = Rect::new(0., -60., 1920., 1200.);

pub const TITLE: f32 = 46.;
pub const H2: f32 = 32.;
pub const BODY: f32 = 26.;
pub const SMALL: f32 = 22.;
/// Card header titles (one line with the source).
pub const CARD_TITLE: f32 = 28.;
pub const RADIUS: f32 = 18.;

pub const POSTER_W: f32 = 200.;
pub const POSTER_H: f32 = 300.;
