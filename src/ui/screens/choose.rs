//! A pop-up that first asks the server for its choices (quality profiles, categories) and then
//! lets you pick one.
use crate::core::config::{ServiceConfig, ServiceKind};
use crate::core::http::Transport;
use crate::domain::api::ApiResult;
use crate::graphics::renderer::{Rect, Renderer};
use crate::ui::{
    Action, Ctx, Hit, Key, Screen,
    jobs::Loader,
    menu::{Item, Menu},
    theme::*,
    widgets,
};
use std::sync::Arc;

/// What to send, what to show, and whether it is the one in use.
#[derive(Clone, Debug)]
pub struct Choice<T> {
    pub value: T,
    pub label: String,
    pub current: bool,
}

type Load<T> = dyn Fn(&dyn Transport, &ServiceConfig) -> ApiResult<Vec<Choice<T>>> + Send + Sync;
type Pick<T> = dyn Fn(&dyn Transport, &ServiceConfig, &T) -> ApiResult<()> + Send + Sync;

pub struct Choose<T> {
    title: String,
    done: &'static str,
    kind: ServiceKind,
    load: Arc<Load<T>>,
    pick: Arc<Pick<T>>,
    data: Loader<Vec<Choice<T>>>,
    asked: bool,
    menu: Option<Menu>,
}

impl<T: Clone + Send + 'static> Choose<T> {
    pub fn new(
        kind: ServiceKind,
        title: impl Into<String>,
        done: &'static str,
        load: impl Fn(&dyn Transport, &ServiceConfig) -> ApiResult<Vec<Choice<T>>>
        + Send
        + Sync
        + 'static,
        pick: impl Fn(&dyn Transport, &ServiceConfig, &T) -> ApiResult<()> + Send + Sync + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            done,
            kind,
            load: Arc::new(load),
            pick: Arc::new(pick),
            data: Loader::default(),
            asked: false,
            menu: None,
        }
    }

    fn build(&self, choices: Vec<Choice<T>>) -> Menu {
        let items = choices
            .into_iter()
            .map(|choice| {
                let (pick, value) = (self.pick.clone(), choice.value.clone());
                let (kind, done) = (self.kind, self.done);
                Item::new(choice.label, "", move |ctx| {
                    super::common::run_action(ctx, kind, done, move |t, c| pick(t, c, &value))
                })
                .checked(choice.current)
            })
            .collect();
        Menu::new(self.title.clone(), items)
    }
}

impl<T: Clone + Send + 'static> Screen for Choose<T> {
    fn overlay(&self) -> bool {
        true
    }

    fn update(&mut self, ctx: &mut Ctx) {
        if !self.asked {
            self.asked = true;
            let (load, c) = (self.load.clone(), ctx.config(self.kind).clone());
            self.data.request(ctx.jobs, ctx.time, move |t| load(t, &c));
        }
        if self.data.poll(ctx.jobs)
            && let Some(choices) = self.data.data.take()
        {
            if choices.is_empty() {
                self.data.error = Some(format!("{} has none set up", self.kind.name()));
            } else {
                self.menu = Some(self.build(choices));
            }
        }
    }

    fn point(&mut self, hit: Hit, ctx: &mut Ctx) -> bool {
        self.menu.as_mut().is_some_and(|m| m.point(hit, ctx))
    }

    fn key(&mut self, key: Key, ctx: &mut Ctx) -> Action {
        match (self.menu.as_mut(), key) {
            (Some(menu), _) => menu.key(key, ctx),
            (None, Key::Back | Key::Ok | Key::Menu) => Action::Pop,
            _ => Action::None,
        }
    }

    fn draw(&mut self, r: &mut Renderer, ctx: &mut Ctx) {
        if let Some(menu) = self.menu.as_mut() {
            menu.draw(r, ctx);
            return;
        }
        r.fill(SHADE, BG().alpha(0.7));
        let panel = Rect::new(580., 420., 760., 240.);
        r.rounded(panel, 24., PANEL());
        widgets::fitted(
            r,
            panel.x + 40.,
            panel.y + 36.,
            &self.title,
            H2,
            crate::graphics::renderer::Weight::Semibold,
            TEXT(),
            panel.w - 80.,
        );
        widgets::status(
            r,
            ctx.icons,
            panel.x + 40.,
            panel.y + 110.,
            true,
            self.data.error.as_deref(),
            false,
        );
    }
}

/// The quality profiles of Radarr or Sonarr, for one movie or series.
pub fn quality(app: crate::domain::arr::Arr, kind: ServiceKind, id: i64, current: i64) -> Action {
    use crate::domain::arr;
    Action::Push(Box::new(Choose::new(
        kind,
        "Quality profile",
        "Quality profile changed",
        move |t, c| {
            Ok(arr::quality_profiles(t, c, app)?
                .into_iter()
                .map(|p| Choice {
                    current: p.id == current,
                    value: p.id,
                    label: p.name,
                })
                .collect())
        },
        move |t, c, profile| arr::set_quality(t, c, app, id, *profile),
    )))
}
