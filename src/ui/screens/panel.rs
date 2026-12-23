//! The screen of the simple applets (Blocky, Prometheus, Grafana, Numa): a status pill, number
//! tiles, buttons for what the app's API allows, and lists. One `Spec` per app.
use super::cards::tone_colour;
use super::common::{not_set_up, not_set_up_key, run_action};
use super::radarr::action_row;
use super::stats;
use crate::core::config::{ServiceConfig, ServiceKind};
use crate::core::http::Transport;
use crate::domain::api::ApiResult;
use crate::domain::panel::Panel;
use crate::domain::{blocky, grafana, numa, prometheus};
use crate::graphics::renderer::{Rect, Renderer, Weight};
use crate::ui::{Action, Ctx, Hit, Key, Screen, jobs::Loader, theme::*, widgets, zone};

type Act = fn(&dyn Transport, &ServiceConfig) -> ApiResult<()>;

pub struct Spec {
    pub kind: ServiceKind,
    pub fetch: fn(&dyn Transport, &ServiceConfig) -> ApiResult<Panel>,
    /// Icon, label, message when done, what to do. Buttons run at once; none is destructive.
    pub actions: &'static [(&'static str, &'static str, &'static str, Act)],
}

pub fn spec(kind: ServiceKind) -> Option<&'static Spec> {
    static BLOCKY: Spec = Spec {
        kind: ServiceKind::Blocky,
        fetch: blocky::panel,
        actions: &[
            ("play", "Enable blocking", "Blocking on", blocky::enable),
            ("pause", "Pause 5 minutes", "Blocking paused", |t, c| {
                blocky::disable(t, c, 5)
            }),
            ("pause", "Pause 30 minutes", "Blocking paused", |t, c| {
                blocky::disable(t, c, 30)
            }),
            (
                "refresh-outline",
                "Refresh lists",
                "Lists reloading",
                blocky::refresh_lists,
            ),
            (
                "trash-outline",
                "Flush cache",
                "Cache cleared",
                blocky::flush_cache,
            ),
        ],
    };
    static PROMETHEUS: Spec = Spec {
        kind: ServiceKind::Prometheus,
        fetch: prometheus::panel,
        actions: &[(
            "refresh-outline",
            "Reload configuration",
            "Configuration reloaded",
            prometheus::reload,
        )],
    };
    static GRAFANA: Spec = Spec {
        kind: ServiceKind::Grafana,
        fetch: grafana::panel,
        actions: &[],
    };
    static NUMA: Spec = Spec {
        kind: ServiceKind::Numa,
        fetch: numa::panel,
        actions: &[
            ("play", "Blocking on", "Blocking on", |t, c| {
                numa::set_blocking(t, c, true)
            }),
            ("pause", "Blocking off", "Blocking off", |t, c| {
                numa::set_blocking(t, c, false)
            }),
            ("pause", "Pause 5 minutes", "Blocking paused", |t, c| {
                numa::pause(t, c, 5)
            }),
            ("pause", "Pause 30 minutes", "Blocking paused", |t, c| {
                numa::pause(t, c, 30)
            }),
            ("play", "Resume now", "Blocking resumed", numa::unpause),
            (
                "trash-outline",
                "Clear cache",
                "Cache cleared",
                numa::flush_cache,
            ),
        ],
    };
    match kind {
        ServiceKind::Blocky => Some(&BLOCKY),
        ServiceKind::Prometheus => Some(&PROMETHEUS),
        ServiceKind::Grafana => Some(&GRAFANA),
        ServiceKind::Numa => Some(&NUMA),
        _ => None,
    }
}

pub struct PanelScreen {
    spec: &'static Spec,
    data: Loader<Panel>,
    button: usize,
    /// The list that has the focus; `None` while the buttons do.
    list: Option<usize>,
    row: [usize; LISTS],
    scroll: [widgets::Scroll; LISTS],
}

/// More lists than any of these apps shows.
const LISTS: usize = 4;
const STEP: f32 = 56.;

/// How many rows each list on screen has, left to right.
fn lengths(p: &Panel) -> Vec<usize> {
    p.lists
        .iter()
        .map(|(_, rows)| rows.len())
        .filter(|n| *n > 0)
        .take(LISTS)
        .collect()
}

impl PanelScreen {
    pub fn new(kind: ServiceKind) -> Self {
        Self {
            spec: spec(kind).expect("a panel applet"),
            data: Loader::default(),
            button: 0,
            list: None,
            row: [0; LISTS],
            scroll: Default::default(),
        }
    }
}

impl Screen for PanelScreen {
    fn update(&mut self, ctx: &mut Ctx) {
        self.data.poll(ctx.jobs);
        let kind = self.spec.kind;
        if ctx.configured(kind) && self.data.due(ctx.jobs, ctx.time, 10.) {
            let c = ctx.config(kind).clone();
            let fetch = self.spec.fetch;
            self.data.request(ctx.jobs, ctx.time, move |t| fetch(t, &c));
        }
    }

    fn point(&mut self, hit: Hit, ctx: &mut Ctx) -> bool {
        if !ctx.configured(self.spec.kind) {
            return hit.zone == zone::BUTTONS;
        }
        if hit.zone == zone::BUTTONS {
            self.button = hit.index;
            self.list = None;
            return true;
        }
        let list = usize::from(hit.zone.wrapping_sub(zone::ROWS));
        if list < LISTS {
            self.list = Some(list);
            self.row[list] = hit.index;
            return true;
        }
        false
    }

    fn key(&mut self, key: Key, ctx: &mut Ctx) -> Action {
        let kind = self.spec.kind;
        if !ctx.configured(kind) {
            return not_set_up_key(key);
        }
        let n = self.spec.actions.len();
        let lengths = self.data.data.as_ref().map(lengths).unwrap_or_default();
        self.list = match self.list {
            // With no buttons the lists always have the focus.
            None if n == 0 && !lengths.is_empty() => Some(0),
            Some(_) if lengths.is_empty() => None,
            list => list.map(|l| l.min(lengths.len() - 1)),
        };
        if let Some(list) = self.list {
            let last = lengths[list] - 1;
            let row = self.row[list].min(last);
            match key {
                Key::Up if row == 0 && n > 0 => self.list = None,
                Key::Up => self.row[list] = row.saturating_sub(1),
                Key::Down => self.row[list] = (row + 1).min(last),
                Key::PageUp => self.row[list] = row.saturating_sub(5),
                Key::PageDown => self.row[list] = (row + 5).min(last),
                Key::Left if list > 0 => self.list = Some(list - 1),
                Key::Right => self.list = Some((list + 1).min(lengths.len() - 1)),
                Key::Left | Key::Back => return Action::FocusRail,
                _ => {}
            }
            return Action::None;
        }
        match key {
            Key::Down if !lengths.is_empty() => self.list = Some(0),
            Key::Left if self.button == 0 => return Action::FocusRail,
            Key::Left => self.button -= 1,
            Key::Right if n > 0 => self.button = (self.button + 1).min(n - 1),
            Key::Back => return Action::FocusRail,
            Key::Ok => {
                if let Some((_, _, done, act)) = self.spec.actions.get(self.button) {
                    let act = *act;
                    return run_action(ctx, kind, done, move |t, c| act(t, c));
                }
            }
            _ => {}
        }
        Action::None
    }

    fn draw(&mut self, r: &mut Renderer, ctx: &mut Ctx) {
        let kind = self.spec.kind;
        widgets::heading(r, CONTENT.x, TOP, kind.name());
        if !ctx.configured(kind) {
            not_set_up(r, ctx, kind, 220.);
            return;
        }
        let Some(p) = self.data.data.clone() else {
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
        stats::pill(r, &p.status, tone_colour(p.tone));
        let error = self.data.error.clone().or(p.note.clone());
        if let Some(error) = error {
            widgets::fitted(
                r,
                CONTENT.x + 340.,
                TOP + 33.,
                &error,
                SMALL,
                Weight::Regular,
                RED(),
                800.,
            );
        }
        let tiles: Vec<(String, &str, _)> = p
            .tiles
            .iter()
            .map(|(v, l, tone)| {
                let colour = if *tone == crate::domain::panel::Tone::Plain {
                    TEXT()
                } else {
                    tone_colour(*tone)
                };
                (v.clone(), l.as_str(), colour)
            })
            .collect();
        stats::tiles(r, 160., &tiles);
        let mut top = 300.;
        if !self.spec.actions.is_empty() {
            let buttons: Vec<(&str, String)> = self
                .spec
                .actions
                .iter()
                .map(|(icon, label, _, _)| (*icon, (*label).to_owned()))
                .collect();
            self.button = self.button.min(buttons.len() - 1);
            let focus = if self.list.is_none() {
                self.button
            } else {
                usize::MAX
            };
            action_row(r, ctx, top, &buttons, focus);
            top += 110.;
        }
        let lists: Vec<_> = p
            .lists
            .iter()
            .filter(|(_, rows)| !rows.is_empty())
            .take(LISTS)
            .collect();
        let n = lists.len().max(1) as f32;
        let w = (CONTENT.w - (n - 1.) * 24.) / n;
        for (k, (title, rows)) in lists.iter().enumerate() {
            let rect = Rect::new(CONTENT.x + k as f32 * (w + 24.), top, w, 1040. - top);
            let body = widgets::card(
                r,
                ctx.icons,
                rect,
                super::settings::kind_icon(kind),
                &format!("From {}", kind.name()),
                title,
            );
            let focus = (self.list == Some(k)).then_some(self.row[k]);
            let shown = widgets::rows(
                r,
                rect,
                body,
                STEP,
                rows.len(),
                k,
                focus,
                &mut self.scroll[k],
            );
            for (j, y) in shown {
                let (name, detail, tone) = &rows[j];
                widgets::fitted(
                    r,
                    rect.x + 30.,
                    y,
                    name,
                    BODY,
                    Weight::Regular,
                    TEXT(),
                    w * 0.6,
                );
                widgets::text_right(
                    r,
                    rect.right() - 30.,
                    y,
                    detail,
                    SMALL,
                    Weight::Regular,
                    tone_colour(*tone),
                );
            }
            r.pop_clip();
        }
    }
}
