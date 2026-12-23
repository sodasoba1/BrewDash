//! Bazarr: how many subtitles are missing, which episodes and movies they belong to, the
//! subtitle providers and Bazarr's own health issues. Run a scheduled task now (Menu key).
use super::common::{not_set_up, not_set_up_key, run_action};
use crate::core::config::ServiceKind;
use crate::domain::bazarr::{self, Media, Missing, Overview};
use crate::graphics::renderer::{Color, Rect, Renderer, Weight};
use crate::ui::{
    Action, Ctx, Hit, Key, Screen,
    jobs::Loader,
    menu::{Item, Menu},
    theme::*,
    widgets, zone,
};

const KIND: ServiceKind = ServiceKind::Bazarr;
const ROW: f32 = 76.;

/// The scheduled tasks Bazarr listed, each runnable now (one already running is left out).
fn tasks_menu(o: &Overview) -> Menu {
    let mut items = vec![Item::new("Let paused providers try again", "play", |ctx| {
        run_action(ctx, KIND, "Providers reset", bazarr::reset_providers)
    })];
    items.extend(o.tasks.iter().filter(|t| !t.running).map(|t| {
        let id = t.id.clone();
        Item::new(format!("Run: {}", t.name), "refresh-outline", move |ctx| {
            run_action(ctx, KIND, "Task started", move |tr, c| {
                bazarr::run_task(tr, c, &id)
            })
        })
    }));
    Menu::new("Bazarr options", items)
}

/// One missing subtitle: look for it now.
fn missing_menu(x: &Missing) -> Menu {
    let (media, id) = (x.media, x.id);
    let label = match media {
        Media::Episode => "Search all missing for this series",
        Media::Movie => "Search now",
    };
    Menu::new(
        x.title.clone(),
        vec![Item::new(label, "search-outline", move |ctx| {
            run_action(ctx, KIND, "Subtitle search started", move |t, c| {
                bazarr::search_missing(t, c, media, id)
            })
        })],
    )
    .subtitle(missing_sub(x))
}

pub fn load(ctx: &mut Ctx, loader: &mut Loader<Overview>, every: f64) {
    loader.poll(ctx.jobs);
    if ctx.configured(KIND) && loader.due(ctx.jobs, ctx.time, every) {
        let c = ctx.config(KIND).clone();
        loader.request(ctx.jobs, ctx.time, move |t| bazarr::overview(t, &c));
    }
}

/// "2 health issues", "1 provider paused", "12 subtitles missing" or "Nothing missing", with
/// its colour.
pub fn status_label(o: &Overview) -> (String, Color) {
    let plural = |n: usize| if n == 1 { "" } else { "s" };
    let throttled = o.throttled();
    let missing = (o.episodes + o.movies).max(0);
    if !o.health.is_empty() {
        (
            format!("{} health issue{}", o.health.len(), plural(o.health.len())),
            ORANGE(),
        )
    } else if throttled > 0 {
        (
            format!("{throttled} provider{} paused", plural(throttled)),
            ORANGE(),
        )
    } else if missing > 0 {
        (format!("{missing} subtitles missing"), MUTED())
    } else {
        ("Nothing missing".into(), ACCENT())
    }
}

/// 1234 -> "1.2k".
fn compact(n: i64) -> String {
    match n {
        n if n >= 10_000 => format!("{}k", n / 1000),
        n if n >= 1000 => format!("{:.1}k", n as f64 / 1e3),
        n => n.to_string(),
    }
}

fn missing_sub(x: &Missing) -> String {
    let mut parts: Vec<String> = Vec::new();
    parts.push(
        match x.media {
            Media::Episode => "Episode",
            Media::Movie => "Movie",
        }
        .into(),
    );
    if !x.detail.is_empty() {
        parts.push(x.detail.clone());
    }
    if !x.languages.is_empty() {
        parts.push(x.languages.join(", "));
    }
    parts.join(" · ")
}

/// One line of the right-hand card: a health issue or a provider.
struct Line {
    title: String,
    sub: String,
    state: &'static str,
    color: Color,
}

fn lines(o: &Overview) -> Vec<Line> {
    let mut out: Vec<Line> = o
        .health
        .iter()
        .map(|h| Line {
            title: if h.object.is_empty() {
                "Health".into()
            } else {
                h.object.clone()
            },
            sub: h.issue.clone(),
            state: "Issue",
            color: ORANGE(),
        })
        .collect();
    out.extend(o.providers.iter().map(|p| Line {
        title: p.name.clone(),
        sub: if p.throttled() {
            if p.retry.is_empty() {
                p.status.clone()
            } else {
                format!("{} · tries again {}", p.status, p.retry)
            }
        } else {
            "Subtitle provider".into()
        },
        state: if p.throttled() { "Paused" } else { "Working" },
        color: if p.throttled() { ORANGE() } else { ACCENT() },
    }));
    out
}

#[derive(Default)]
pub struct Bazarr {
    data: Loader<Overview>,
    /// 0 = missing subtitles, 1 = health and providers.
    list: usize,
    offset: [usize; 2],
    scroll: [widgets::Scroll; 2],
}

impl Bazarr {
    fn len(&self, list: usize) -> usize {
        self.data.data.as_ref().map_or(0, |o| {
            if list == 0 {
                o.missing.len()
            } else {
                o.health.len() + o.providers.len()
            }
        })
    }
}

impl Screen for Bazarr {
    fn update(&mut self, ctx: &mut Ctx) {
        load(ctx, &mut self.data, 15.);
    }

    fn point(&mut self, hit: Hit, ctx: &mut Ctx) -> bool {
        if !ctx.configured(KIND) {
            return hit.zone == zone::BUTTONS;
        }
        let list = usize::from(hit.zone.wrapping_sub(zone::ROWS));
        if list < 2 && hit.index < self.len(list) {
            self.list = list;
            self.offset[list] = hit.index;
            return true;
        }
        false
    }

    fn key(&mut self, key: Key, ctx: &mut Ctx) -> Action {
        if !ctx.configured(KIND) {
            return not_set_up_key(key);
        }
        let last = self.len(self.list).saturating_sub(1);
        match key {
            Key::Left if self.list == 0 => return Action::FocusRail,
            Key::Left => self.list = 0,
            Key::Right => self.list = 1,
            Key::Back => return Action::FocusRail,
            Key::Menu => {
                if let Some(o) = self.data.data.as_ref() {
                    return Action::Push(Box::new(tasks_menu(o)));
                }
            }
            Key::Ok if self.list == 0 => {
                let menu = self.data.data.as_ref().and_then(|o| {
                    o.missing
                        .get(self.offset[0].min(o.missing.len().saturating_sub(1)))
                        .filter(|x| x.id > 0)
                        .map(missing_menu)
                });
                if let Some(menu) = menu {
                    return Action::Push(Box::new(menu));
                }
            }
            Key::Up => self.offset[self.list] = self.offset[self.list].saturating_sub(1),
            Key::Down => self.offset[self.list] = (self.offset[self.list] + 1).min(last),
            Key::PageUp => self.offset[self.list] = self.offset[self.list].saturating_sub(5),
            Key::PageDown => self.offset[self.list] = (self.offset[self.list] + 5).min(last),
            _ => {}
        }
        Action::None
    }

    fn draw(&mut self, r: &mut Renderer, ctx: &mut Ctx) {
        widgets::heading(r, CONTENT.x, TOP, "Bazarr");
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
        let pill_w = r.measure(&label, BODY, Weight::Semibold) + 56.;
        let pill = Rect::new(CONTENT.right() - pill_w, TOP + 20., pill_w, 56.);
        r.rounded(pill, 28., color.alpha(0.18));
        r.rounded(Rect::new(pill.x + 20., pill.y + 22., 12., 12.), 6., color);
        widgets::text(
            r,
            pill.x + 42.,
            pill.y + 13.,
            &label,
            BODY,
            Weight::Semibold,
            color,
        );
        if !o.version.is_empty() {
            widgets::text_right(
                r,
                pill.x - 24.,
                TOP + 33.,
                &format!("v{}", o.version),
                SMALL,
                Weight::Regular,
                FAINT(),
            );
        }
        if let Some(error) = &self.data.error {
            widgets::fitted(
                r,
                CONTENT.x + 300.,
                TOP + 33.,
                error,
                SMALL,
                Weight::Regular,
                RED(),
                900.,
            );
        }

        let throttled = o.throttled();
        let tiles = [
            (
                compact(o.episodes),
                "Episodes missing",
                if o.episodes > 0 { ORANGE() } else { TEXT() },
            ),
            (
                compact(o.movies),
                "Movies missing",
                if o.movies > 0 { ORANGE() } else { TEXT() },
            ),
            (
                format!("{} of {}", o.providers.len() - throttled, o.providers.len()),
                "Providers working",
                if throttled > 0 { ORANGE() } else { TEXT() },
            ),
            (
                o.health.len().to_string(),
                "Health issues",
                if o.health.is_empty() {
                    TEXT()
                } else {
                    ORANGE()
                },
            ),
            (o.announcements.to_string(), "Announcements", MUTED()),
        ];
        let y = 160.;
        let w = (CONTENT.w - 4. * 20.) / 5.;
        for (i, (value, label, color)) in tiles.iter().enumerate() {
            let rect = Rect::new(CONTENT.x + i as f32 * (w + 20.), y, w, 110.);
            r.gradient(rect, RADIUS, CARD_TOP(), CARD_BOTTOM());
            widgets::fitted(
                r,
                rect.x + 26.,
                rect.y + 18.,
                value,
                H2,
                Weight::Semibold,
                *color,
                w - 40.,
            );
            widgets::fitted(
                r,
                rect.x + 26.,
                rect.y + 66.,
                label,
                SMALL,
                Weight::Regular,
                MUTED(),
                w - 40.,
            );
        }
        let note = o.note.clone().unwrap_or_else(|| {
            "The first 30 episodes and 30 movies still missing a subtitle".into()
        });
        widgets::fitted(
            r,
            CONTENT.x,
            y + 130.,
            &note,
            SMALL,
            Weight::Regular,
            if o.note.is_some() { ORANGE() } else { MUTED() },
            CONTENT.w,
        );

        let left = Rect::new(CONTENT.x, 330., CONTENT.w * 0.62, 710.);
        let right = Rect::new(
            left.right() + 24.,
            330.,
            CONTENT.right() - left.right() - 24.,
            710.,
        );
        self.draw_missing(r, ctx, left, &o.missing);
        self.draw_lines(r, ctx, right, &lines(&o));
    }
}

impl Bazarr {
    fn draw_missing(&mut self, r: &mut Renderer, ctx: &Ctx, card: Rect, list: &[Missing]) {
        let body = widgets::card(
            r,
            ctx.icons,
            card,
            "chatbubble-ellipses-outline",
            "From Bazarr",
            "Missing subtitles",
        );
        if self.list == 0 {
            r.rounded(Rect::new(card.x, card.y, 5., 40.), 2.5, ACCENT());
        }
        if list.is_empty() {
            widgets::text(
                r,
                card.x + 30.,
                body + 10.,
                "No subtitles missing",
                BODY,
                Weight::Regular,
                MUTED(),
            );
            return;
        }
        let focus = (self.list == 0).then_some(self.offset[0]);
        let rows = widgets::rows(
            r,
            card,
            body,
            ROW,
            list.len(),
            0,
            focus,
            &mut self.scroll[0],
        );
        for (n, y) in rows {
            let x = &list[n];
            widgets::fitted(
                r,
                card.x + 30.,
                y,
                &x.title,
                SMALL,
                Weight::Semibold,
                TEXT(),
                card.w - 60.,
            );
            widgets::fitted(
                r,
                card.x + 30.,
                y + 30.,
                &missing_sub(x),
                19.,
                Weight::Regular,
                MUTED(),
                card.w - 60.,
            );
        }
        r.pop_clip();
    }

    fn draw_lines(&mut self, r: &mut Renderer, ctx: &Ctx, card: Rect, list: &[Line]) {
        let body = widgets::card(
            r,
            ctx.icons,
            card,
            "pulse-outline",
            "From Bazarr",
            "Providers and health",
        );
        if self.list == 1 {
            r.rounded(Rect::new(card.x, card.y, 5., 40.), 2.5, ACCENT());
        }
        if list.is_empty() {
            widgets::text(
                r,
                card.x + 30.,
                body + 10.,
                "No providers set up",
                BODY,
                Weight::Regular,
                MUTED(),
            );
            return;
        }
        let focus = (self.list == 1).then_some(self.offset[1]);
        let rows = widgets::rows(
            r,
            card,
            body,
            ROW,
            list.len(),
            1,
            focus,
            &mut self.scroll[1],
        );
        for (n, y) in rows {
            let x = &list[n];
            widgets::fitted(
                r,
                card.x + 30.,
                y,
                &x.title,
                SMALL,
                Weight::Semibold,
                TEXT(),
                card.w - 200.,
            );
            widgets::text_right(
                r,
                card.right() - 30.,
                y,
                x.state,
                SMALL,
                Weight::Semibold,
                x.color,
            );
            widgets::fitted(
                r,
                card.x + 30.,
                y + 30.,
                &x.sub,
                19.,
                Weight::Regular,
                MUTED(),
                card.w - 60.,
            );
        }
        r.pop_clip();
    }
}
