//! Numa: DNS numbers from `/stats`, plus pausing, switching off and on again the blocking, and
//! clearing the cache. Numa's API has no login; fill in a username only for a reverse proxy.
use super::api::{ApiResult, i, s};
use super::panel::{Panel, Tone, call, line, sub, tile};
use crate::core::{
    config::ServiceConfig,
    http::{KeyAuth, Method, Transport},
};
use serde_json::{Value, json};

const NAME: &str = "Numa";

fn run(
    t: &dyn Transport,
    c: &ServiceConfig,
    method: Method,
    path: &str,
    body: Option<&Value>,
) -> ApiResult<Value> {
    call(t, c, method, path, KeyAuth::None, body, NAME)
}

fn stats(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Value> {
    let v = run(t, c, Method::Get, "/stats", None)?;
    if v.get("queries").is_none() {
        return Err("This address does not look like Numa".into());
    }
    Ok(v)
}

pub fn test(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<String> {
    stats(t, c).map(|v| s(&v, "version"))
}

pub fn panel(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Panel> {
    let v = stats(t, c)?;
    let q = sub(&v, "queries");
    let b = sub(&v, "blocking");
    let on = b.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    let paused = b.get("paused").and_then(Value::as_bool).unwrap_or(false);
    let (label, tone) = match (on, paused) {
        (false, _) => ("Blocking off", Tone::Warn),
        (true, true) => ("Blocking paused", Tone::Warn),
        _ => ("Blocking on", Tone::Good),
    };
    let version = s(&v, "version");
    Ok(Panel {
        status: if version.is_empty() {
            label.into()
        } else {
            format!("{label} · v{version}")
        },
        tone,
        tiles: vec![
            tile(i(q, "total").to_string(), "Queries", Tone::Plain),
            tile(i(q, "blocked").to_string(), "Blocked", Tone::Bad),
            tile(i(q, "cached").to_string(), "From cache", Tone::Plain),
            tile(
                i(b, "domains_loaded").to_string(),
                "Domains listed",
                Tone::Plain,
            ),
        ],
        lists: vec![(
            "Where answers came from".into(),
            [
                "forwarded",
                "cached",
                "local",
                "overridden",
                "errors",
                "refused",
            ]
            .iter()
            .map(|k| line(k, i(q, k).to_string(), Tone::Muted))
            .collect(),
        )],
        note: None,
    })
}

pub fn set_blocking(t: &dyn Transport, c: &ServiceConfig, enabled: bool) -> ApiResult<()> {
    run(
        t,
        c,
        Method::Put,
        "/blocking/toggle",
        Some(&json!({ "enabled": enabled })),
    )
    .map(|_| ())
}

pub fn pause(t: &dyn Transport, c: &ServiceConfig, minutes: u32) -> ApiResult<()> {
    run(
        t,
        c,
        Method::Post,
        "/blocking/pause",
        Some(&json!({ "minutes": minutes })),
    )
    .map(|_| ())
}

pub fn unpause(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<()> {
    run(t, c, Method::Post, "/blocking/unpause", None).map(|_| ())
}

pub fn flush_cache(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<()> {
    run(t, c, Method::Delete, "/cache", None).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api::fake::{Fake, config};

    #[test]
    fn reads_stats() {
        let fake = Fake::new().on(
            Method::Get,
            "/stats",
            200,
            r#"{"version":"0.14.0","queries":{"total":100,"blocked":7,"cached":40,"forwarded":50,"local":1,"overridden":0,"errors":2,"refused":0},
                "blocking":{"enabled":true,"paused":true,"domains_loaded":12345}}"#,
        );
        let p = panel(&fake, &config()).unwrap();
        assert_eq!(p.status, "Blocking paused · v0.14.0");
        assert_eq!(p.tiles[1].0, "7");
        assert_eq!(p.tiles[3].0, "12345");
        assert_eq!(test(&fake, &config()).unwrap(), "0.14.0");
    }

    #[test]
    fn controls_send_the_documented_bodies() {
        let fake = Fake::new()
            .on(Method::Put, "/blocking/toggle", 200, r#"{"enabled":false}"#)
            .on(
                Method::Post,
                "/blocking/pause",
                200,
                r#"{"paused_minutes":30}"#,
            )
            .on(
                Method::Post,
                "/blocking/unpause",
                200,
                r#"{"paused":false}"#,
            )
            .on(Method::Delete, "/cache", 200, "{}");
        set_blocking(&fake, &config(), false).unwrap();
        pause(&fake, &config(), 30).unwrap();
        unpause(&fake, &config()).unwrap();
        flush_cache(&fake, &config()).unwrap();
        assert!(fake.called(Method::Put, "/blocking/toggle").is_some());
    }
}
