//! Technitium DNS Server: the last day's numbers, top lists and pausing blocking.
use super::common::{not_set_up, not_set_up_key, run_action};
use super::radarr::action_row;
use super::stats;
use crate::core::config::ServiceKind;
use crate::domain::technitium::{self, Overview};
use crate::graphics::renderer::{Color, Rect, Renderer};
use crate::ui::{
    Action, Ctx, Hit, Key, Screen, format,
    jobs::Loader,
    menu::{Item, Menu},
    theme::*,
    widgets, zone,
};

const KIND: ServiceKind = ServiceKind::Technitium;

/// Pause choices, in minutes. Blocking comes back on by itself when the time is up.
const CHOICES: [(&str, u32); 3] = [
    ("Pause blocking 5 minutes", 5),
    ("Pause blocking 30 minutes", 30),
    ("Pause blocking 1 hour", 60),
];

/// Hold OK: blocking on or off for good, and upkeep.
fn options_menu(blocking: bool) -> Menu {
    Menu::new(
        "Technitium options",
        vec![
            Item::new("Blocking", "shield-checkmark-outline", move |ctx| {
                let done = if blocking {
                    "Blocking is off"
                } else {
                    "Blocking is on"
                };
                run_action(ctx, KIND, done, move |t, c| {
                    technitium::set_blocking(t, c, !blocking)
                })
            })
            .checked(blocking),
            Item::new("Update block lists", "refresh-outline", |ctx| {
                run_action(
                    ctx,
                    KIND,
                    "Updating the block lists",
                    technitium::refresh_lists,
                )
            }),
            Item::new("Clear the DNS cache", "trash-outline", |ctx| {
                run_action(ctx, KIND, "Cache cleared", technitium::clear_cache)
            }),
        ],
    )
}

pub fn pause_blocking(ctx: &mut Ctx, minutes: u32) {
    let c = ctx.config(KIND).clone();
    ctx.jobs.action("Blocking paused", move |t| {
        technitium::pause_blocking(t, &c, minutes)
    });
}

/// "Blocking on" or "Blocking off".
pub fn status_label(o: &Overview) -> (String, Color) {
    if o.summary.blocking {
        ("Blocking on".into(), ACCENT())
    } else {
        ("Blocking off".into(), ORANGE())
    }
}

#[derive(Default)]
pub struct Technitium {
    data: Loader<Overview>,
    button: usize,
    shown_at: Option<f64>,
}

impl Technitium {
    fn buttons() -> Vec<(&'static str, String)> {
        CHOICES
            .iter()
            .map(|(label, _)| ("pause", (*label).into()))
            .collect()
    }
}

impl Screen for Technitium {
    fn update(&mut self, ctx: &mut Ctx) {
        if self.data.poll(ctx.jobs) {
            self.shown_at.get_or_insert(ctx.time);
        }
        if ctx.configured(KIND) && self.data.due(ctx.jobs, ctx.time, 10.) {
            let c = ctx.config(KIND).clone();
            self.data
                .request(ctx.jobs, ctx.time, move |t| technitium::overview(t, &c));
        }
    }

    fn point(&mut self, hit: Hit, ctx: &mut Ctx) -> bool {
        if !ctx.configured(KIND) {
            return hit.zone == zone::BUTTONS;
        }
        if hit.zone == zone::BUTTONS {
            self.button = hit.index;
            return true;
        }
        false
    }

    fn key(&mut self, key: Key, ctx: &mut Ctx) -> Action {
        if !ctx.configured(KIND) {
            return not_set_up_key(key);
        }
        let buttons = Self::buttons();
        match key {
            Key::Left if self.button == 0 => return Action::FocusRail,
            Key::Left => self.button -= 1,
            Key::Right => self.button = (self.button + 1).min(buttons.len() - 1),
            Key::Back => return Action::FocusRail,
            Key::Menu => {
                if let Some(o) = self.data.data.as_ref() {
                    return Action::Push(Box::new(options_menu(o.summary.blocking)));
                }
            }
            Key::Ok => {
                if let Some((_, minutes)) = CHOICES.get(self.button) {
                    pause_blocking(ctx, *minutes);
                }
            }
            _ => {}
        }
        Action::None
    }

    fn draw(&mut self, r: &mut Renderer, ctx: &mut Ctx) {
        widgets::heading(r, CONTENT.x, TOP, "Technitium DNS");
        if !ctx.configured(KIND) {
            not_set_up(r, ctx, KIND, 220.);
            return;
        }
        let Some(o) = self.data.data.clone() else {
            widgets::status(
                r,
                ctx.icons,
                CONTENT.x,
                200.,
                true,
                self.data.error.as_deref(),
                false,
            );
            return;
        };
        let (label, color) = status_label(&o);
        let left = stats::pill(r, &label, color);
        if !o.summary.version.is_empty() {
            stats::caption(r, left, &format!("v{}", o.summary.version));
        }
        if let Some(error) = &self.data.error {
            widgets::fitted(
                r,
                CONTENT.x + 340.,
                TOP + 33.,
                error,
                SMALL,
                crate::graphics::renderer::Weight::Regular,
                RED(),
                800.,
            );
        }

        let s = &o.summary;
        stats::tiles(
            r,
            160.,
            &[
                (s.queries.to_string(), "DNS queries", TEXT()),
                (s.blocked.to_string(), "Blocked by lists", RED()),
                (format!("{:.1}%", s.percent), "Blocked share", ORANGE()),
                (s.clients.to_string(), "Clients", TEXT()),
            ],
        );
        let buttons = Self::buttons();
        self.button = self.button.min(buttons.len() - 1);
        action_row(r, ctx, 300., &buttons, self.button);

        let card = Rect::new(CONTENT.x, 410., CONTENT.w * 0.58, 630.);
        let body = widgets::card(
            r,
            ctx.icons,
            card,
            "pulse-outline",
            "From Technitium DNS",
            "Last 24 hours",
        );
        let weight = crate::graphics::renderer::Weight::Regular;
        widgets::text_right(
            r,
            card.right() - 30.,
            card.y + 40.,
            "all queries",
            SMALL,
            weight,
            BLUE(),
        );
        widgets::text_right(
            r,
            card.right() - 180.,
            card.y + 40.,
            "blocked",
            SMALL,
            weight,
            RED(),
        );
        let n = o.history.len();
        let hour_now = format::now().hour() as i64;
        let data: Vec<(f64, f64)> = o.history.iter().map(|h| (h.0 as f64, h.1 as f64)).collect();
        let grow = stats::grow(self.shown_at.unwrap_or(ctx.time), ctx.time);
        let hourly = true;
        stats::overlay_bars(
            r,
            Rect::new(
                card.x + 30.,
                body + 10.,
                card.w - 60.,
                card.bottom() - body - 40.,
            ),
            &data,
            (BLUE().alpha(0.55), RED()),
            grow,
            |i| {
                if hourly && i % 4 == 0 {
                    let back = (n - 1 - i) as i64;
                    Some(format!("{:02}:00", (hour_now - back).rem_euclid(24)))
                } else if !hourly && i % (n / 6).max(1) == 0 {
                    Some(format!("-{}d", n - 1 - i))
                } else {
                    None
                }
            },
        );

        let x = card.right() + 24.;
        let w = CONTENT.right() - x;
        for (n, (title, icon, items)) in [
            ("Top queried", "globe-outline", &o.top_queried),
            ("Top blocked", "shield-outline", &o.top_blocked),
            ("Top clients", "desktop-outline", &o.top_clients),
        ]
        .into_iter()
        .enumerate()
        {
            let rect = Rect::new(x, 410. + n as f32 * 215., w, 200.);
            stats::top_list(r, ctx, rect, icon, "Technitium", title, items, 3);
        }
    }
}
