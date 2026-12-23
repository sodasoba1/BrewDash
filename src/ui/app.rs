//! The app: navigation rail, sections, the screen stack, toasts, connection tests and the
//! phone companion.
use super::{
    Action, Ctx, Key, Screen,
    images::Images,
    jobs::{Jobs, Ticket},
    screens,
    theme::*,
    widgets::{self, Icons},
};
use crate::adapters::{
    companion::{Companion, Event},
    storage::Storage,
};
use crate::core::config::ServiceConfig;
use crate::core::{
    config::{ServiceKind, Settings},
    http::Transport,
};
use crate::domain::connection::{self, ConnState};
use crate::graphics::renderer::{Color, Rect, Renderer, Weight};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Dashboard,
    Calendar,
    Sabnzbd,
    Radarr,
    Sonarr,
    Seerr,
    Pihole,
    Nzbget,
    Qbittorrent,
    Prowlarr,
    Tautulli,
    Bazarr,
    Transmission,
    Deluge,
    UptimeKuma,
    Dashdot,
    Myspeed,
    Adguard,
    Technitium,
    Blocky,
    Prometheus,
    Grafana,
    Numa,
    Sites,
    Settings,
}

impl Section {
    pub const ALL: [Self; 25] = [
        Self::Dashboard,
        Self::Calendar,
        Self::Sabnzbd,
        Self::Radarr,
        Self::Sonarr,
        Self::Seerr,
        Self::Pihole,
        Self::Nzbget,
        Self::Qbittorrent,
        Self::Prowlarr,
        Self::Tautulli,
        Self::Bazarr,
        Self::Transmission,
        Self::Deluge,
        Self::UptimeKuma,
        Self::Dashdot,
        Self::Myspeed,
        Self::Adguard,
        Self::Technitium,
        Self::Blocky,
        Self::Prometheus,
        Self::Grafana,
        Self::Numa,
        Self::Sites,
        Self::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Calendar => "Calendar",
            Self::Pihole => "Pi-hole",
            Self::Nzbget => "NZBGet",
            Self::Qbittorrent => "qBittorrent",
            Self::Prowlarr => "Prowlarr",
            Self::Tautulli => "Tautulli",
            Self::Bazarr => "Bazarr",
            Self::Transmission => "Transmission",
            Self::Deluge => "Deluge",
            Self::UptimeKuma => "Uptime Kuma",
            Self::Dashdot => "dashdot",
            Self::Myspeed => "MySpeed",
            Self::Adguard => "AdGuard Home",
            Self::Technitium => "Technitium DNS",
            Self::Blocky => "Blocky",
            Self::Prometheus => "Prometheus",
            Self::Grafana => "Grafana",
            Self::Numa => "Numa",
            Self::Sites => "My sites",
            Self::Sabnzbd => "SABnzbd",
            Self::Radarr => "Radarr",
            Self::Sonarr => "Sonarr",
            Self::Seerr => "Seerr",
            Self::Settings => "Settings",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Dashboard => "home-outline",
            Self::Calendar => "calendar-outline",
            Self::Pihole => "shield-checkmark-outline",
            Self::Nzbget => "download-outline",
            Self::Qbittorrent => "swap-vertical-outline",
            Self::Prowlarr => "search-outline",
            Self::Tautulli => "eye-outline",
            Self::Bazarr => "chatbubble-ellipses-outline",
            Self::Transmission => "arrow-down-outline",
            Self::Deluge => "flash-outline",
            Self::UptimeKuma => "pulse-outline",
            Self::Dashdot => "server-outline",
            Self::Myspeed => "speedometer-outline",
            Self::Adguard => "shield-outline",
            Self::Technitium => "layers-outline",
            Self::Blocky => "shield-outline",
            Self::Prometheus => "flame-outline",
            Self::Grafana => "grid-outline",
            Self::Numa => "globe-outline",
            Self::Sites => "globe-outline",
            Self::Sabnzbd => "cloud-download-outline",
            Self::Radarr => "film-outline",
            Self::Sonarr => "tv-outline",
            Self::Seerr => "sparkles-outline",
            Self::Settings => "settings-outline",
        }
    }

    fn index(self) -> usize {
        Self::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }

    /// The screen of a service.
    pub fn of(kind: ServiceKind) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.service() == Some(kind))
    }

    /// The service a screen belongs to, `None` for the built-in sections.
    pub fn service(self) -> Option<ServiceKind> {
        match self {
            Self::Sabnzbd => Some(ServiceKind::Sabnzbd),
            Self::Radarr => Some(ServiceKind::Radarr),
            Self::Sonarr => Some(ServiceKind::Sonarr),
            Self::Seerr => Some(ServiceKind::Seerr),
            Self::Pihole => Some(ServiceKind::Pihole),
            Self::Nzbget => Some(ServiceKind::Nzbget),
            Self::Qbittorrent => Some(ServiceKind::Qbittorrent),
            Self::Prowlarr => Some(ServiceKind::Prowlarr),
            Self::Tautulli => Some(ServiceKind::Tautulli),
            Self::Bazarr => Some(ServiceKind::Bazarr),
            Self::Transmission => Some(ServiceKind::Transmission),
            Self::Deluge => Some(ServiceKind::Deluge),
            Self::UptimeKuma => Some(ServiceKind::UptimeKuma),
            Self::Dashdot => Some(ServiceKind::Dashdot),
            Self::Myspeed => Some(ServiceKind::Myspeed),
            Self::Adguard => Some(ServiceKind::Adguard),
            Self::Technitium => Some(ServiceKind::Technitium),
            Self::Blocky => Some(ServiceKind::Blocky),
            Self::Prometheus => Some(ServiceKind::Prometheus),
            Self::Grafana => Some(ServiceKind::Grafana),
            Self::Numa => Some(ServiceKind::Numa),
            _ => None,
        }
    }

    /// The menu entries: only services in use (see `Settings::in_use`), and My sites only
    /// once switched on.
    pub fn rail(settings: &Settings) -> Vec<Self> {
        Self::ALL
            .into_iter()
            .filter(|s| s.service().is_none_or(|k| settings.in_use(k)))
            .filter(|s| *s != Self::Sites || settings.sites_enabled)
            .collect()
    }
}

/// Spacing and tile size of the menu entries: they shrink when more apps are enabled, down to a
/// size that is still readable. Past that the menu scrolls.
fn rail_metrics(count: usize) -> (f32, f32) {
    let step = (RAIL_SPACE / count.max(1) as f32).clamp(RAIL_MIN_STEP, RAIL_STEP);
    (step, 72f32.min(step - 16.))
}

/// How many entries fit on the screen at once.
fn rail_visible(count: usize) -> usize {
    ((RAIL_SPACE / rail_metrics(count).0 + 0.01) as usize).min(count)
}

/// The first entry shown. It only moves when `anchor` would be out of view, so pointing at an
/// entry with the Magic Remote never scrolls the list from under the pointer.
fn rail_scroll(top: usize, anchor: usize, count: usize, visible: usize) -> usize {
    let top = top.min(anchor);
    let top = top.max((anchor + 1).saturating_sub(visible));
    top.min(count.saturating_sub(visible))
}

pub struct App {
    pub settings: Settings,
    storage: Option<Storage>,
    jobs: Jobs,
    images: Images,
    icons: Icons,
    sections: Vec<Option<Box<dyn Screen>>>,
    section: Section,
    rail: Option<usize>,
    /// First menu entry on screen once the menu is long enough to scroll.
    rail_top: usize,
    rail_scroll: widgets::Scroll,
    /// 0 = closed, 1 = the menu with labels is fully open.
    rail_open: f32,
    /// How far the current screen and the top pop-up have come in (1 = in place).
    screen_in: f32,
    popup_in: f32,
    /// When a pop-up last closed, so one opening from another does not blink.
    popup_closed: f64,
    /// What was on screen when `screen_in` last started.
    shown: Section,
    stack: Vec<Box<dyn Screen>>,
    toasts: Vec<(String, f64)>,
    companion: Option<Companion>,
    /// The keyboard's typing-only phone page, separate from the setup page.
    typing: Option<Companion>,
    /// Set while `typing` is an app's settings page: the app, what its settings hold on screen, and
    /// how deep in the stack its edit screen is (the page closes with it).
    form: Option<(ServiceKind, ServiceConfig, usize)>,
    conn: [ConnState; ServiceKind::ALL.len()],
    tests: [Option<Ticket<ConnState>>; ServiceKind::ALL.len()],
    time: f64,
    /// When the remote or pointer was last used (`time` clock), for dimming the screen.
    last_input: f64,
    exit_armed: f64,
    pub quit: bool,
}

/// How dark the dimming layer is after `idle` seconds without input, when dimming starts after
/// `minutes` (0 = never): it fades in over three seconds to 70 % black.
fn dim_alpha(idle: f64, minutes: u32) -> f32 {
    if minutes == 0 {
        return 0.;
    }
    let past = idle - f64::from(minutes) * 60.;
    (past / 3.).clamp(0., 1.) as f32 * 0.7
}

impl App {
    pub fn new(
        settings: Settings,
        storage: Option<Storage>,
        transport: Arc<dyn Transport>,
        icons: Icons,
    ) -> Self {
        let mut app = Self {
            settings,
            storage,
            jobs: Jobs::new(transport),
            images: Images::default(),
            icons,
            sections: Section::ALL.iter().map(|_| None).collect(),
            section: Section::Dashboard,
            rail: None,
            rail_top: 0,
            rail_scroll: widgets::Scroll::default(),
            rail_open: 0.,
            screen_in: 1.,
            popup_in: 1.,
            popup_closed: f64::NEG_INFINITY,
            shown: Section::Dashboard,
            stack: Vec::new(),
            toasts: Vec::new(),
            companion: None,
            typing: None,
            form: None,
            conn: std::array::from_fn(|_| ConnState::NotConfigured),
            tests: Default::default(),
            time: 0.,
            last_input: 0.,
            exit_armed: f64::NEG_INFINITY,
            quit: false,
        };
        super::theme::apply_keys(&app.settings.theme, &app.settings.accent);
        super::jobs::set_refresh(&app.settings.refresh);
        widgets::set_motion(!app.settings.reduce_motion);
        for kind in ServiceKind::ALL {
            app.test(kind);
        }
        // Always open on the dashboard; with nothing set up it shows set-up cards that lead to
        // Settings.
        app
    }

    /// The factor on every font size: 0.9 small, 1.12 large, else 1.
    pub fn text_scale(&self) -> f32 {
        match self.settings.text_size.as_str() {
            "small" => 0.9,
            "large" => 1.12,
            _ => 1.,
        }
    }

    fn test(&mut self, kind: ServiceKind) {
        let config = self.settings.get(kind).clone();
        if !config.enabled {
            self.conn[kind.index()] = ConnState::NotConfigured;
            self.tests[kind.index()] = None;
            return;
        }
        self.conn[kind.index()] = ConnState::Testing;
        self.tests[kind.index()] =
            Some(self.jobs.spawn(move |t| connection::test(t, kind, &config)));
    }

    pub fn toast(&mut self, message: impl Into<String>) {
        self.toasts.push((message.into(), self.time));
    }

    fn save(&mut self, settings: Settings) {
        let changed: Vec<ServiceKind> = ServiceKind::ALL
            .into_iter()
            .filter(|k| settings.get(*k) != self.settings.get(*k))
            .collect();
        // Looks and dimming change nothing on the servers: no reload, no new tests.
        let looks_only = {
            let mut same = settings.clone();
            same.theme.clone_from(&self.settings.theme);
            same.accent.clone_from(&self.settings.accent);
            same.dim_after_min = self.settings.dim_after_min;
            same.refresh.clone_from(&self.settings.refresh);
            same.text_size.clone_from(&self.settings.text_size);
            same.reduce_motion = self.settings.reduce_motion;
            same == self.settings
        };
        self.settings = settings;
        super::theme::apply_keys(&self.settings.theme, &self.settings.accent);
        super::jobs::set_refresh(&self.settings.refresh);
        widgets::set_motion(!self.settings.reduce_motion);
        if let Some(storage) = &self.storage
            && let Err(error) = storage.save(&self.settings)
        {
            self.toast(format!("Could not save settings: {error}"));
        }
        if let Some(companion) = &self.companion {
            companion.update_snapshot(&self.settings);
        }
        if let (Some(page), Some(settings)) = (&self.typing, self.form_settings()) {
            page.update_snapshot(&settings);
        }
        if looks_only {
            return;
        }
        self.images.retry_failed();
        self.jobs.epoch += 1;
        for kind in changed {
            self.test(kind);
        }
    }

    fn apply(&mut self, action: Action) {
        match action {
            Action::None => {}
            Action::Push(screen) => {
                if screen.overlay() {
                    self.popup_in = if self.time - self.popup_closed < 0.05 {
                        0.7
                    } else {
                        0.
                    };
                } else {
                    self.screen_in = 0.;
                }
                widgets::forget_glides();
                self.stack.push(screen);
            }
            Action::Pop => {
                match self.stack.pop() {
                    Some(screen) if screen.overlay() => self.popup_closed = self.time,
                    Some(_) => self.screen_in = 0.,
                    None => {}
                }
                widgets::forget_glides();
            }
            Action::Toast(message) => self.toast(message),
            Action::SaveSettings(settings) => self.save(*settings),
            Action::FocusRail => {
                self.rail = Some(
                    Section::rail(&self.settings)
                        .iter()
                        .position(|s| *s == self.section)
                        .unwrap_or(0),
                )
            }
            Action::Go(section) => {
                self.stack.clear();
                self.section = section;
                self.rail = None;
            }
            Action::StartPhone => self.start_phone(),
            Action::StartTyping(title) => self.start_typing(&title),
            Action::StartForm(kind, now) => self.start_form(kind, *now),
            Action::StopTyping => {
                self.form = None;
                if let Some(typing) = self.typing.take() {
                    typing.stop();
                }
            }
            Action::Test(kind) => self.test(kind),
            Action::Many(actions) => {
                for action in actions {
                    self.apply(action);
                }
            }
        }
    }

    /// The saved settings with the edit screen's unsaved ones for the app being set up.
    fn form_settings(&self) -> Option<Settings> {
        let (kind, now, _) = self.form.as_ref()?;
        let mut settings = self.settings.clone();
        *settings.get_mut(*kind) = now.clone();
        Some(settings)
    }

    fn start_form(&mut self, kind: ServiceKind, now: ServiceConfig) {
        // The keyboard is on top, the edit screen below it.
        self.form = Some((kind, now, self.stack.len().saturating_sub(1)));
        let Some(settings) = self.form_settings() else {
            return;
        };
        if let Some(page) = self.typing.as_ref().filter(|p| p.running()) {
            page.update_snapshot(&settings);
            return;
        }
        match Companion::start_app(&settings, kind) {
            Ok(companion) => self.typing = Some(companion),
            Err(error) => {
                self.form = None;
                self.toast(error);
            }
        }
    }

    /// The phone saved the app being set up: the edit screen shows it and the keyboard closes.
    /// The page stays up, so the phone can show the test result and try again.
    fn form_saved(&mut self, kind: ServiceKind) {
        let config = self.settings.get(kind).clone();
        for screen in &mut self.stack {
            screen.configured(kind, &config);
        }
        if let Some((_, now, depth)) = self.form.as_mut() {
            *now = config;
            if self.stack.len() == *depth + 1 && self.stack.last().is_some_and(|s| s.overlay()) {
                self.apply(Action::Pop);
            }
        }
    }

    fn start_typing(&mut self, title: &str) {
        if self.typing.as_ref().is_some_and(Companion::running) {
            return;
        }
        match Companion::start_typing(&self.settings, title) {
            Ok(companion) => self.typing = Some(companion),
            Err(error) => self.toast(error),
        }
    }

    pub fn typing_url(&self) -> Option<&str> {
        self.typing
            .as_ref()
            .filter(|c| c.running())
            .map(|c| c.url.as_str())
    }

    fn start_phone(&mut self) {
        if self.companion.as_ref().is_some_and(Companion::running) {
            return;
        }
        match Companion::start(&self.settings) {
            Ok(companion) => self.companion = Some(companion),
            Err(error) => self.toast(error),
        }
    }

    pub fn phone_url(&self) -> Option<&str> {
        self.companion
            .as_ref()
            .filter(|c| c.running())
            .map(|c| c.url.as_str())
    }

    fn section_screen(&mut self) -> &mut Box<dyn Screen> {
        let index = self.section.index();
        let section = self.section;
        self.sections[index].get_or_insert_with(|| screens::make(section))
    }

    /// Runs `f` with the context and a screen: the top of the stack, or the current section.
    fn with_top<R>(&mut self, f: impl FnOnce(&mut dyn Screen, &mut Ctx) -> R) -> R {
        self.section_screen();
        let phone = self
            .companion
            .as_ref()
            .filter(|c| c.running())
            .map(|c| c.url.clone());
        let typing = self.typing_url().map(str::to_owned);
        let Self {
            settings,
            jobs,
            images,
            icons,
            conn,
            stack,
            sections,
            section,
            time,
            ..
        } = self;
        let mut ctx = Ctx {
            settings,
            jobs,
            images,
            icons,
            time: *time,
            phone: phone.as_deref(),
            typing: typing.as_deref(),
            conn,
        };
        let screen: &mut dyn Screen = match stack.last_mut() {
            Some(top) => top.as_mut(),
            None => sections[section.index()]
                .as_mut()
                .expect("section created")
                .as_mut(),
        };
        f(screen, &mut ctx)
    }

    /// The Magic Remote pointer moved to (x, y) in logical pixels: focus what is under it.
    pub fn pointer(&mut self, x: f32, y: f32) -> bool {
        self.last_input = self.time;
        let Some(hit) = super::hit_at(x, y) else {
            return false;
        };
        if hit.zone == super::zone::RAIL {
            if self.stack.is_empty() {
                self.rail = Some(hit.index);
            }
            return self.stack.is_empty();
        }
        if self.stack.is_empty() {
            self.rail = None;
        }
        self.with_top(|screen, ctx| screen.point(hit, ctx))
    }

    /// A pointer click: focus the target, then choose it.
    pub fn click(&mut self, x: f32, y: f32) {
        if self.pointer(x, y) {
            self.key(Key::Ok);
        }
    }

    pub fn key(&mut self, key: Key) {
        self.last_input = self.time;
        if self.stack.is_empty()
            && let Some(focus) = self.rail
        {
            match key {
                Key::Up => self.rail = Some(focus.saturating_sub(1)),
                Key::Down => {
                    let last = Section::rail(&self.settings).len() - 1;
                    self.rail = Some((focus + 1).min(last));
                }
                Key::Ok | Key::Right => {
                    let list = Section::rail(&self.settings);
                    self.section = list[focus.min(list.len() - 1)];
                    self.rail = None;
                }
                Key::Menu => {
                    let list = Section::rail(&self.settings);
                    let menu = self.rail_menu(list[focus.min(list.len() - 1)]);
                    self.apply(Action::Push(Box::new(menu)));
                }
                Key::Back => {
                    if self.section != Section::Dashboard {
                        self.section = Section::Dashboard;
                        self.rail = Some(0);
                    } else if self.time - self.exit_armed < 2.5 {
                        self.quit = true;
                    } else {
                        self.exit_armed = self.time;
                        self.toast("Press Back again to exit");
                    }
                }
                _ => {}
            }
            return;
        }
        let action = self.with_top(|screen, ctx| screen.key(key, ctx));
        self.apply(action);
    }

    /// Per-frame work before drawing. `dt` is seconds since the last frame.
    /// Moves the transitions on. They run in about a sixth of a second.
    fn animate(&mut self, dt: f32) {
        if self.shown != self.section {
            self.shown = self.section;
            self.screen_in = 0.;
            widgets::forget_glides();
        }
        let open = self.rail.is_some() && self.stack.is_empty();
        let goal = if open { 1. } else { 0. };
        if !widgets::motion() {
            (self.screen_in, self.popup_in, self.rail_open) = (1., 1., goal);
            return;
        }
        // A slow frame must not swallow the whole transition.
        let step = dt.min(1. / 30.) / 0.17;
        self.screen_in = (self.screen_in + step).min(1.);
        self.popup_in = (self.popup_in + step).min(1.);
        self.rail_open += (goal - self.rail_open).clamp(-step, step);
    }

    /// Hold OK on a menu entry: reload, the app's own web page, or its settings.
    fn rail_menu(&self, section: Section) -> super::menu::Menu {
        use super::menu::{Item, Menu};
        let mut items = vec![Item::new(
            "Refresh now",
            "refresh-outline",
            |ctx: &mut Ctx| {
                ctx.jobs.epoch += 1;
                Action::Toast("Refreshing".into())
            },
        )];
        if let Some(kind) = section.service() {
            let config = self.settings.get(kind);
            // Where the web interface lives when it is not at the root of the address.
            let page = match kind {
                ServiceKind::Pihole => "/admin/",
                _ => "/",
            };
            if let Some(url) = config.url(page).filter(|_| config.configured_for(kind)) {
                items.push(Item::new("Open web page", "open-outline", move |ctx| {
                    ctx.jobs
                        .action(format!("Opening {}", kind.name()), move |_| {
                            crate::adapters::browser::open_site(kind.name(), &url)
                        });
                    Action::None
                }));
            }
            items.push(Item::new(
                "Test the connection",
                "checkmark-circle-outline",
                move |_| Action::Test(kind),
            ));
            items.push(Item::new("Settings", "settings-outline", move |ctx| {
                Action::Push(Box::new(super::screens::settings::ServiceEdit::new(
                    kind,
                    ctx.config(kind).clone(),
                )))
            }));
        }
        let menu = Menu::new(section.label(), items);
        match section.service() {
            Some(kind) => menu.subtitle(self.conn[kind.index()].label()),
            None => menu,
        }
    }

    pub fn update(&mut self, dt: f64) {
        self.time += dt;
        self.animate(dt as f32);
        self.jobs.poll();
        for message in std::mem::take(&mut self.jobs.toasts) {
            self.toast(message);
        }
        for kind in ServiceKind::ALL {
            let i = kind.index();
            if let Some(ticket) = &self.tests[i]
                && let Some(state) = self.jobs.take(ticket)
            {
                self.tests[i] = None;
                let pages = [&self.companion, &self.typing];
                for companion in pages.into_iter().flatten() {
                    companion.set_result(
                        kind,
                        &state.label(),
                        matches!(state, ConnState::Connected { .. }),
                    );
                }
                self.conn[i] = state;
            }
        }
        if self
            .form
            .as_ref()
            .is_some_and(|(_, _, depth)| self.stack.len() < *depth)
        {
            // The app's settings were left: its phone page goes too.
            self.apply(Action::StopTyping);
        }
        let mut events: Vec<(bool, Event)> = Vec::new();
        if let Some(companion) = &self.companion {
            events.extend(companion.events().into_iter().map(|e| (false, e)));
        }
        if let Some(page) = self.typing.as_ref().filter(|_| self.form.is_some()) {
            events.extend(page.events().into_iter().map(|e| (true, e)));
        }
        if !events.is_empty() {
            let mut form_saved = None;
            let mut settings = self.settings.clone();
            let mut saved = false;
            let mut typed = Vec::new();
            let mut refused: Vec<(ServiceKind, String)> = Vec::new();
            for (from_form, event) in events {
                match event {
                    Event::Patch(kind, mut patch) => {
                        if from_form && let Some((_, now, _)) = &self.form {
                            // On top of what was already entered on the TV but not saved.
                            *settings.get_mut(kind) = now.clone();
                            form_saved = Some(kind);
                        }
                        if let Some(owner) = patch
                            .api_key
                            .as_deref()
                            .and_then(|key| settings.key_owner(kind, key))
                        {
                            patch.api_key = None;
                            let message = format!(
                                "That is the {} API key, not the {} one. Copy the key from {}.",
                                owner.name(),
                                kind.name(),
                                kind.name()
                            );
                            let pages = [&self.companion, &self.typing];
                            for page in pages.into_iter().flatten() {
                                page.set_result(kind, &message, false);
                            }
                            refused.push((kind, message));
                        }
                        let config = settings.get_mut(kind);
                        patch.apply(config);
                        saved = true;
                    }
                    // A refused key is not tested: the phone keeps showing why it was refused.
                    Event::Test(kind) if refused.iter().any(|(k, _)| *k == kind) => {}
                    Event::Test(kind) => {
                        // Applied after the save below, so the test uses the new values.
                        typed.push(Err(kind));
                    }
                    Event::Typed(text) => typed.push(Ok(text)),
                    Event::AddSite(site) => {
                        if settings.sites.len() < crate::core::config::MAX_SITES {
                            settings.sites.push(site);
                            saved = true;
                        }
                    }
                    Event::Accounts(tmdb, trakt) => {
                        if let Some(key) = tmdb {
                            settings.tmdb_key = key;
                        }
                        if let Some(id) = trakt {
                            settings.trakt_client_id = id;
                        }
                        saved = true;
                    }
                    Event::RemoveSite(index) => {
                        if index < settings.sites.len() {
                            settings.sites.remove(index);
                            saved = true;
                        }
                    }
                }
            }
            for (_, message) in refused {
                self.toast(message);
            }
            if saved {
                self.save(settings);
                self.toast("Settings updated from your phone");
            }
            if let Some(kind) = form_saved {
                self.form_saved(kind);
            }
            for item in typed {
                match item {
                    Err(kind) => self.test(kind),
                    Ok(text) => {
                        let action = self.with_top(|screen, ctx| screen.typed(&text, ctx));
                        self.apply(action);
                    }
                }
            }
        }
        // Text from the keyboard's search page goes to the top screen, like the setup page's.
        let typed: Vec<String> = self
            .typing
            .as_ref()
            .map(|t| {
                t.events()
                    .into_iter()
                    .filter_map(|e| match e {
                        Event::Typed(text) => Some(text),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        for text in typed {
            let action = self.with_top(|screen, ctx| screen.typed(&text, ctx));
            self.apply(action);
        }
        // Keep the visible section fresh even under an overlay, plus the top screen.
        let section = self.section;
        self.section_screen();
        {
            let phone = self.phone_url().map(str::to_owned);
            let typing = self.typing_url().map(str::to_owned);
            let Self {
                settings,
                jobs,
                images,
                icons,
                conn,
                sections,
                time,
                stack,
                ..
            } = self;
            let mut ctx = Ctx {
                settings,
                jobs,
                images,
                icons,
                time: *time,
                phone: phone.as_deref(),
                typing: typing.as_deref(),
                conn,
            };
            if let Some(screen) = sections[section.index()].as_mut() {
                screen.update(&mut ctx);
            }
            if let Some(top) = stack.last_mut() {
                top.update(&mut ctx);
            }
        }
        self.toasts.retain(|(_, at)| self.time - at < 4.);
    }

    pub fn draw(&mut self, r: &mut Renderer) {
        self.images.frame(&mut self.jobs, r);
        self.section_screen();
        let phone = self.phone_url().map(str::to_owned);
        let typing = self.typing_url().map(str::to_owned);
        let section = self.section;
        let rail = self.rail;
        let Self {
            settings,
            jobs,
            images,
            icons,
            conn,
            sections,
            time,
            stack,
            toasts,
            last_input,
            rail_top,
            rail_scroll: rail_y,
            rail_open,
            screen_in,
            popup_in,
            ..
        } = self;
        let mut ctx = Ctx {
            settings,
            jobs,
            images,
            icons,
            time: *time,
            phone: phone.as_deref(),
            typing: typing.as_deref(),
            conn,
        };
        let first = stack.iter().rposition(|s| !s.overlay());
        let list = Section::rail(ctx.settings);
        let visible = rail_visible(list.len());
        let anchor = rail.unwrap_or_else(|| list.iter().position(|s| *s == section).unwrap_or(0));
        *rail_top = rail_scroll(*rail_top, anchor, list.len(), visible);
        let top = *rail_top;
        rail_y.to(top as f32 * rail_metrics(list.len()).0);
        rail_y.step();
        let scroll = rail_y.offset;
        widgets::begin_frame();
        widgets::begin_layer(usize::MAX);
        draw_rail(r, &ctx, &list, section, rail, stack.is_empty(), scroll);
        // Only the top screen keeps pointer targets, so each draw starts a fresh list.
        // Screens are drawn lifted; pop-ups (menus, keyboards) are centred and are not.
        // `part` is how far it has come in: it fades and rises into place (pointer targets don't).
        let lift = |r: &mut Renderer, on: bool, part: f32| {
            let dy = if on { -LIFT } else { 0. };
            let left = (1. - part).powi(3);
            r.set_offset_y(dy + left * 26.);
            r.set_alpha(1. - left);
            super::set_hit_offset(dy);
        };
        let (screen_in, popup_in) = (*screen_in, *popup_in);
        if first.is_none()
            && let Some(screen) = sections[section.index()].as_mut()
        {
            super::clear_hits();
            widgets::begin_layer(0);
            lift(r, true, screen_in);
            screen.draw(r, &mut ctx);
        }
        let last = stack.len();
        for (n, screen) in stack.iter_mut().enumerate().skip(first.unwrap_or(0)) {
            super::clear_hits();
            widgets::begin_layer(n + 1);
            let popup = screen.overlay();
            let part = match popup {
                true if n + 1 == last => popup_in,
                true => 1.,
                false => screen_in,
            };
            lift(r, !popup, part);
            screen.draw(r, &mut ctx);
        }
        lift(r, false, 1.);
        // Not over a pop-up: that has the screen to itself.
        if *rail_open > 0. && stack.is_empty() {
            let left = (1. - *rail_open).powi(3);
            r.set_offset_x(-left * 90.);
            r.set_alpha(1. - left);
            widgets::begin_layer(usize::MAX - 1);
            draw_rail_open(r, &ctx, &list, section, anchor, scroll);
            r.set_offset_x(0.);
            r.set_alpha(1.);
        }
        if stack.is_empty() {
            let width = if rail.is_some() { RAIL_OPEN_W } else { RAIL_W };
            let (step, _) = rail_metrics(list.len());
            for (row, i) in (top..top + visible).enumerate() {
                super::hit(
                    Rect::new(0., RAIL_START - 8. + row as f32 * step, width, step),
                    super::zone::RAIL,
                    i,
                );
            }
        }
        let dim = dim_alpha(*time - *last_input, ctx.settings.dim_after_min);
        if dim > 0. {
            r.fill(Rect::new(0., 0., 1920., 1080.), Color(0., 0., 0., dim));
        }
        if let Some((message, at)) = toasts.last() {
            let age = (*time - at) as f32;
            let left = if widgets::motion() {
                (1. - age / 0.17).clamp(0., 1.).powi(3)
            } else {
                0.
            };
            let fade = ((4. - age).clamp(0., 0.4) / 0.4).min(1. - left);
            let w = r.measure(message, BODY, Weight::Semibold) + 64.;
            let rect = Rect::new((1920. - w) / 2., 960. + left * 30., w, 64.);
            r.rounded(rect, 32., PANEL_HI().alpha(fade));
            widgets::text(
                r,
                rect.x + 32.,
                rect.y + 17.,
                message,
                BODY,
                Weight::Semibold,
                TEXT().alpha(fade),
            );
        }
    }

    #[cfg(test)]
    pub fn top_is_overlay(&self) -> bool {
        self.stack.last().is_some_and(|s| s.overlay())
    }

    #[cfg(test)]
    pub fn depth(&self) -> usize {
        self.stack.len()
    }

    #[cfg(test)]
    pub fn current(&self) -> (Section, Option<usize>) {
        (self.section, self.rail)
    }
}

const RAIL_START: f32 = 136.;
const RAIL_STEP: f32 = 93.;
const RAIL_MIN_STEP: f32 = 64.;
const RAIL_SPACE: f32 = 1080. - RAIL_START - 20.;

/// The part of the menu that scrolls.
fn rail_view(width: f32, count: usize) -> Rect {
    let (step, _) = rail_metrics(count);
    let h = rail_visible(count) as f32 * step;
    Rect::new(0., RAIL_START - 8., width, h + 8.)
}

fn draw_rail(
    r: &mut Renderer,
    ctx: &Ctx,
    list: &[Section],
    section: Section,
    rail: Option<usize>,
    active: bool,
    scroll: f32,
) {
    let (step, size) = rail_metrics(list.len());
    r.fill(Rect::new(0., 0., RAIL_W, 1080.), RAIL());
    ctx.icons
        .draw(r, "app", Rect::new(30., 44., 60., 60.), TEXT());
    r.push_clip(rail_view(RAIL_W, list.len()));
    for (i, s) in list.iter().enumerate() {
        let y = RAIL_START + i as f32 * step - scroll;
        if y + size < RAIL_START - 8. || y > 1080. {
            continue;
        }
        let selected = *s == section;
        let focused = active && rail == Some(i);
        let tile = Rect::new(24., y, size, size);
        if selected {
            r.rounded(tile, 20., PANEL_HI());
        }
        if focused {
            widgets::focus_ring(r, tile, 20.);
        }
        let color = if selected || focused { TEXT() } else { MUTED() };
        ctx.icons.draw(r, s.icon(), tile.inset(size / 4.), color);
        if selected {
            r.rounded(
                Rect::new(0., y + size / 4.5, 5., size * 0.55),
                2.5,
                ACCENT(),
            );
        }
    }
    r.pop_clip();
}

/// The expanded rail with labels, shown while it has focus.
fn draw_rail_open(
    r: &mut Renderer,
    ctx: &Ctx,
    list: &[Section],
    section: Section,
    focus: usize,
    scroll: f32,
) {
    let (step, size) = rail_metrics(list.len());
    // A shade beside the open menu that fades out, so no hard-edged box is left over the screen.
    const FADE: f32 = 260.;
    const STRIPS: usize = 26;
    for i in 0..STRIPS {
        let t = i as f32 / STRIPS as f32;
        let a = 0.92 * (1. - t) * (1. - t);
        r.fill(
            Rect::new(
                RAIL_OPEN_W + t * FADE,
                0.,
                FADE / STRIPS as f32 + 0.5,
                1080.,
            ),
            BG().alpha(a),
        );
    }
    r.fill(Rect::new(0., 0., RAIL_OPEN_W, 1080.), RAIL());
    widgets::text(r, 40., 56., "BrewDash", H2, Weight::Semibold, TEXT());
    let visible = rail_visible(list.len());
    if visible < list.len() {
        let track = visible as f32 * step;
        let part = track / list.len() as f32;
        let x = RAIL_OPEN_W - 10.;
        r.rounded(
            Rect::new(
                x,
                RAIL_START + scroll / step * part,
                4.,
                visible as f32 * part,
            ),
            2.,
            MUTED(),
        );
    }
    r.push_clip(rail_view(RAIL_OPEN_W, list.len()));
    if let Some(at) = list.iter().position(|s| *s == section)
        && at != focus
    {
        let y = RAIL_START + at as f32 * step - scroll;
        r.rounded(Rect::new(20., y, RAIL_OPEN_W - 40., size), 20., PANEL_HI());
    }
    let y = RAIL_START + focus as f32 * step - scroll;
    widgets::pill(r, Rect::new(20., y, RAIL_OPEN_W - 40., size), 20., TEXT());
    for (i, s) in list.iter().enumerate() {
        let y = RAIL_START + i as f32 * step - scroll;
        if y + size < RAIL_START - 8. || y > 1080. {
            continue;
        }
        let row = Rect::new(20., y, RAIL_OPEN_W - 40., size);
        let focused = i == focus;
        let color = if focused { BG() } else { TEXT() };
        ctx.icons.draw(
            r,
            s.icon(),
            Rect::new(row.x + 20., row.y + (size - 40.) / 2., 40., 40.),
            color,
        );
        widgets::text(
            r,
            row.x + 80.,
            row.y + (size - 32.) / 2.,
            s.label(),
            BODY,
            Weight::Semibold,
            color,
        );
    }
    r.pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api::fake::Fake;

    #[test]
    fn a_long_menu_scrolls_only_when_the_entry_leaves_view() {
        let count = Section::ALL.len();
        let visible = rail_visible(count);
        assert!(visible < count);
        assert_eq!(rail_visible(10), 10);
        assert_eq!(rail_scroll(0, visible - 1, count, visible), 0);
        assert_eq!(rail_scroll(0, visible, count, visible), 1);
        assert_eq!(rail_scroll(5, 7, count, visible), 5);
        assert_eq!(rail_scroll(5, 2, count, visible), 2);
        assert_eq!(rail_scroll(0, count - 1, count, visible), count - visible);
    }

    #[test]
    fn hold_ok_on_a_menu_entry_opens_its_options() {
        let mut app = app();
        app.key(Key::Back);
        app.rail = Some(0);
        app.key(Key::Menu);
        assert_eq!(app.depth(), 1);
        app.key(Key::Back);
        assert_eq!(app.depth(), 0);
        assert_eq!(app.rail, Some(0), "back in the menu where it was");
    }

    #[test]
    fn saving_an_apps_phone_page_fills_its_edit_screen_and_closes_the_keyboard() {
        use crate::adapters::companion::Event;
        let mut app = app();
        let kind = ServiceKind::Radarr;
        // Typed on the TV, not saved yet.
        let draft = ServiceConfig {
            host: "192.168.1.20".into(),
            ..Default::default()
        };
        app.apply(Action::Push(Box::new(
            super::super::screens::settings::ServiceEdit::new(kind, draft.clone()),
        )));
        let edit_depth = app.depth();
        app.apply(Action::Push(Box::new(
            super::super::keyboard::Keyboard::new("Radarr", "", |_, _| Action::None)
                .for_app(kind, draft.clone()),
        )));
        app.form = Some((kind, draft, edit_depth));
        let page = app.form_settings().unwrap();
        assert_eq!(
            page.radarr.host, "192.168.1.20",
            "the form starts from the TV"
        );
        assert!(app.settings.radarr.host.is_empty());

        app.typing = Some(crate::adapters::companion::Companion::fake(
            kind,
            Event::Patch(
                kind,
                crate::core::config::ServicePatch {
                    api_key: Some("token-1".into()),
                    port: Some("7878".into()),
                    ..Default::default()
                },
            ),
        ));
        app.update(0.016);
        assert_eq!(app.settings.radarr.host, "192.168.1.20");
        assert_eq!(app.settings.radarr.api_key, "token-1");
        assert_eq!(app.depth(), edit_depth, "the keyboard closed");
        assert!(app.typing.is_some(), "the phone still sees the result");
        app.apply(Action::Pop);
        app.update(0.016);
        assert!(app.typing.is_none() && app.form.is_none(), "closed with it");
    }

    fn app() -> App {
        App::new(
            Settings::default(),
            None,
            Arc::new(Fake::new()),
            Icons::empty(),
        )
    }

    #[test]
    fn opens_on_the_dashboard_and_navigates_the_rail() {
        let mut app = app();
        assert_eq!(app.current(), (Section::Dashboard, None));
        app.apply(Action::Go(Section::Settings));
        app.key(Key::Back);
        assert_eq!(
            app.current().1,
            Some(7),
            "Back from a section focuses the rail (My sites is off by default)"
        );
        app.key(Key::Up);
        app.key(Key::Up);
        app.key(Key::Ok);
        assert_eq!(app.current(), (Section::Seerr, None));
        app.key(Key::Back);
        app.key(Key::Back);
        assert_eq!(app.current(), (Section::Dashboard, Some(0)));
        app.key(Key::Back);
        assert!(!app.quit, "first Back at the root only warns");
        app.key(Key::Back);
        assert!(app.quit);
    }

    #[test]
    fn settings_opens_the_about_page_beside_phone_setup() {
        let mut app = app();
        app.apply(Action::Go(Section::Settings));
        for _ in 0..7 {
            app.key(Key::Down);
        }
        app.key(Key::Right);
        app.key(Key::Ok);
        assert_eq!(app.depth(), 1, "About opens over Settings");
        app.key(Key::Back);
        assert_eq!(app.depth(), 0);
        assert_eq!(app.current(), (Section::Settings, None));
    }

    #[test]
    fn enabled_extra_apps_join_the_settings_list() {
        let mut app = app();
        app.settings.nzbget.enabled = true;
        app.settings.deluge.enabled = true;
        app.apply(Action::Go(Section::Settings));
        // Five core services, NZBGet, Deluge, Online lists, More services, phone: ten rows.
        for _ in 0..9 {
            app.key(Key::Down);
        }
        app.key(Key::Right);
        app.key(Key::Right);
        app.key(Key::Ok);
        assert_eq!(
            app.depth(),
            1,
            "About is two to the right of the phone button"
        );
        app.key(Key::Back);
        for _ in 0..4 {
            app.key(Key::Up);
        }
        app.key(Key::Ok);
        assert_eq!(app.depth(), 1, "the sixth row opens an app's settings");
        app.key(Key::Back);
        assert_eq!(app.depth(), 0);
    }

    #[test]
    fn appearance_changes_apply_at_once_and_survive_a_save() {
        let mut app = app();
        app.apply(Action::Go(Section::Settings));
        for _ in 0..7 {
            app.key(Key::Down);
        }
        app.key(Key::Right);
        app.key(Key::Ok);
        assert_eq!(app.depth(), 1, "Appearance opens from Settings");
        app.key(Key::Right);
        assert_eq!(app.settings.theme, "oled");
        app.key(Key::Down);
        app.key(Key::Right);
        assert_eq!(app.settings.accent, "green");
        app.key(Key::Down);
        app.key(Key::Right);
        assert_eq!(app.settings.text_size, "large");
        assert_eq!(app.text_scale(), 1.12);
        app.key(Key::Down);
        app.key(Key::Ok);
        assert!(app.settings.reduce_motion);
        app.key(Key::Ok);
        assert!(!app.settings.reduce_motion);
        app.key(Key::Down);
        app.key(Key::Right);
        assert_eq!(app.settings.dim_after_min, 5);
        app.key(Key::Down);
        app.key(Key::Left);
        assert_eq!(app.settings.refresh, "fast");
        assert_eq!(crate::ui::jobs::refresh_percent(&app.settings.refresh), 50);
        assert_eq!(crate::ui::jobs::refresh_percent(""), 100);
        crate::ui::jobs::set_refresh("");
        app.key(Key::Back);
        assert_eq!(app.depth(), 0);
        crate::ui::theme::apply_keys("", "");
    }

    #[test]
    fn dimming_fades_in_only_after_the_idle_time() {
        assert_eq!(dim_alpha(1000., 0), 0.);
        assert_eq!(dim_alpha(299., 5), 0.);
        assert!((dim_alpha(1000., 5) - 0.7).abs() < 1e-6);
        assert!(dim_alpha(301.5, 5) > 0. && dim_alpha(301.5, 5) < 0.7);
    }

    #[test]
    fn about_opens_the_licence_list_and_a_licence_text() {
        let mut app = app();
        app.apply(Action::Go(Section::Settings));
        for _ in 0..7 {
            app.key(Key::Down);
        }
        app.key(Key::Right);
        app.key(Key::Right);
        app.key(Key::Ok);
        app.key(Key::Ok);
        assert_eq!(app.depth(), 2, "the licence list opens over About");
        app.key(Key::Down);
        app.key(Key::Ok);
        assert_eq!(app.depth(), 3, "a licence text opens over the list");
        app.key(Key::Down);
        app.key(Key::PageDown);
        app.key(Key::Back);
        app.key(Key::Back);
        assert_eq!(app.depth(), 1, "Back returns to About");
        app.key(Key::Left);
        assert_eq!(app.depth(), 0);
    }

    #[test]
    fn an_app_joins_the_rail_only_once_it_is_enabled() {
        let mut app = app();
        assert!(!Section::rail(&app.settings).contains(&Section::Nzbget));
        app.settings.nzbget.enabled = true;
        let list = Section::rail(&app.settings);
        assert!(list.contains(&Section::Nzbget));
        assert_eq!(list.last(), Some(&Section::Settings));
        app.apply(Action::Go(Section::Nzbget));
        app.apply(Action::FocusRail);
        assert_eq!(
            app.current().1,
            list.iter().position(|s| *s == Section::Nzbget)
        );
    }

    #[test]
    fn the_pointer_focuses_and_clicks_rail_items() {
        let mut app = app();
        crate::ui::clear_hits();
        crate::ui::hit(Rect::new(0., 300., 120., 110.), crate::ui::zone::RAIL, 3);
        assert!(app.pointer(50., 350.));
        assert_eq!(app.current().1, Some(3));
        app.click(50., 350.);
        assert_eq!(app.current(), (Section::Radarr, None));
        assert!(!app.pointer(1000., 10.), "nothing under the pointer");
    }

    #[test]
    fn every_section_handles_keys_without_services() {
        let mut app = app();
        for section in Section::ALL {
            app.apply(Action::Go(section));
            for key in [
                Key::Down,
                Key::Right,
                Key::Ok,
                Key::Menu,
                Key::Up,
                Key::Left,
                Key::Back,
            ] {
                app.key(key);
                app.update(0.016);
                while app.depth() > 0 {
                    app.key(Key::Back);
                }
                app.apply(Action::Go(section));
            }
        }
    }
}
