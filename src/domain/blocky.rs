//! Blocky: DNS blocking status and numbers, with enable, disable for a while, list refresh and
//! cache flush. Blocky's HTTP API has no login; fill in a username only for a reverse proxy.
//! `/api/stats` answers 503 while statistics are switched off, which is shown as a note.
use super::api::{ApiResult, i};
use super::panel::{Panel, Tone, call, line, sub, tile, top};
use crate::core::{
    config::ServiceConfig,
    http::{KeyAuth, Method, Transport},
};
use serde_json::Value;

const NAME: &str = "Blocky";

fn get(t: &dyn Transport, c: &ServiceConfig, path: &str) -> ApiResult<Value> {
    call(t, c, Method::Get, path, KeyAuth::None, None, NAME)
}

fn status(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Value> {
    let v = get(t, c, "/api/blocking/status")?;
    if v.get("enabled").is_none() {
        return Err("This address does not look like Blocky".into());
    }
    Ok(v)
}

pub fn test(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<String> {
    status(t, c).map(|_| "running".into())
}

pub fn panel(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Panel> {
    let st = status(t, c)?;
    let enabled = st.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    let back = i(&st, "autoEnableInSec");
    let (label, tone) = if enabled {
        ("Blocking on".to_owned(), Tone::Good)
    } else if back > 0 {
        (
            format!("Blocking off for {} min", (back + 59) / 60),
            Tone::Warn,
        )
    } else {
        ("Blocking off".to_owned(), Tone::Warn)
    };
    let mut panel = Panel {
        status: label,
        tone,
        ..Panel::default()
    };
    match get(t, c, "/api/stats") {
        Ok(v) => {
            let kinds = sub(&v, "byResponseType")
                .as_object()
                .cloned()
                .unwrap_or_default();
            let count = |k: &str| kinds.get(k).and_then(Value::as_i64).unwrap_or(0);
            let total: i64 = kinds.values().filter_map(Value::as_i64).sum();
            panel.tiles = vec![
                tile(total.to_string(), "Queries, 24 h", Tone::Plain),
                tile(count("BLOCKED").to_string(), "Blocked", Tone::Bad),
                tile(count("CACHED").to_string(), "From cache", Tone::Plain),
                tile(
                    i(sub(&v, "cache"), "entries").to_string(),
                    "Cache entries",
                    Tone::Plain,
                ),
            ];
            panel.lists = vec![
                (
                    "Top domains".into(),
                    top(sub(&v, "topDomains"), "name", "count", Tone::Muted, 6),
                ),
                (
                    "Top blocked".into(),
                    top(sub(&v, "topBlockedDomains"), "name", "count", Tone::Bad, 6),
                ),
                (
                    "Top clients".into(),
                    top(sub(&v, "topClients"), "name", "count", Tone::Muted, 6),
                ),
            ];
        }
        Err(e) => {
            panel.note = Some(e);
            let groups = super::api::arr(&st, "disabledGroups").len();
            panel.tiles = vec![tile(groups.to_string(), "Groups off", Tone::Plain)];
            panel.lists = vec![(
                "Status".into(),
                vec![line("Statistics", "not available", Tone::Muted)],
            )];
        }
    }
    Ok(panel)
}

pub fn enable(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<()> {
    get(t, c, "/api/blocking/enable").map(|_| ())
}

/// Blocking comes back on by itself after `minutes`.
pub fn disable(t: &dyn Transport, c: &ServiceConfig, minutes: u32) -> ApiResult<()> {
    get(t, c, &format!("/api/blocking/disable?duration={minutes}m")).map(|_| ())
}

pub fn refresh_lists(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<()> {
    call(
        t,
        c,
        Method::Post,
        "/api/lists/refresh",
        KeyAuth::None,
        None,
        NAME,
    )
    .map(|_| ())
}

pub fn flush_cache(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<()> {
    call(
        t,
        c,
        Method::Post,
        "/api/cache/flush",
        KeyAuth::None,
        None,
        NAME,
    )
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api::fake::{Fake, config};

    #[test]
    fn reads_status_and_stats_and_survives_missing_stats() {
        let fake = Fake::new()
            .on(Method::Get, "/api/blocking/status", 200, r#"{"enabled":false,"autoEnableInSec":300,"disabledGroups":["ads"]}"#)
            .on(
                Method::Get,
                "/api/stats",
                200,
                r#"{"byResponseType":{"BLOCKED":5,"CACHED":20,"RESOLVED":75},"cache":{"entries":42},
                    "topDomains":[{"name":"a.example","count":9}],"topBlockedDomains":[],"topClients":[]}"#,
            );
        let p = panel(&fake, &config()).unwrap();
        assert_eq!(p.status, "Blocking off for 5 min");
        assert_eq!(p.tiles[0].0, "100");
        assert_eq!(p.tiles[1].0, "5");
        assert_eq!(p.tiles[3].0, "42");
        assert_eq!(p.lists[0].1[0].0, "a.example");
        let no_stats = Fake::new()
            .on(
                Method::Get,
                "/api/blocking/status",
                200,
                r#"{"enabled":true}"#,
            )
            .on(Method::Get, "/api/stats", 503, "disabled");
        let p = panel(&no_stats, &config()).unwrap();
        assert_eq!(p.status, "Blocking on");
        assert!(p.note.is_some());
    }

    #[test]
    fn actions_use_the_documented_paths() {
        let fake = Fake::new()
            .on(Method::Get, "/api/blocking/disable?duration=30m", 200, "")
            .on(Method::Get, "/api/blocking/enable", 200, "")
            .on(Method::Post, "/api/lists/refresh", 200, "")
            .on(Method::Post, "/api/cache/flush", 200, "");
        disable(&fake, &config(), 30).unwrap();
        enable(&fake, &config()).unwrap();
        refresh_lists(&fake, &config()).unwrap();
        flush_cache(&fake, &config()).unwrap();
        assert!(test(&Fake::new(), &config()).is_err());
    }
}
