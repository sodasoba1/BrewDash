//! Prometheus: scrape targets, firing alerts and the version. Reads `/api/v1/targets`,
//! `/api/v1/alerts` and `/api/v1/status/buildinfo`. The only control is reloading the
//! configuration, which Prometheus allows only when started with `--web.enable-lifecycle`.
use super::api::{ApiResult, arr, s};
use super::panel::{Panel, Tone, call, line, sub, tile};
use crate::core::{
    config::ServiceConfig,
    http::{KeyAuth, Method, Transport},
};
use serde_json::Value;

const NAME: &str = "Prometheus";

fn get(t: &dyn Transport, c: &ServiceConfig, path: &str) -> ApiResult<Value> {
    let v = call(t, c, Method::Get, path, KeyAuth::None, None, NAME)?;
    if s(&v, "status") != "success" {
        return Err(format!("{NAME} did not answer as expected"));
    }
    Ok(sub(&v, "data").clone())
}

pub fn test(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<String> {
    Ok(s(&get(t, c, "/api/v1/status/buildinfo")?, "version"))
}

pub fn panel(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Panel> {
    let targets = get(t, c, "/api/v1/targets")?;
    let version = get(t, c, "/api/v1/status/buildinfo")
        .map(|v| s(&v, "version"))
        .unwrap_or_default();
    let mut note = None;
    let alerts = match get(t, c, "/api/v1/alerts") {
        Ok(v) => v,
        Err(e) => {
            note = Some(e);
            Value::Null
        }
    };
    let active = arr(&targets, "activeTargets");
    let up = active.iter().filter(|x| s(x, "health") == "up").count();
    let down: Vec<_> = active.iter().filter(|x| s(x, "health") != "up").collect();
    let firing: Vec<_> = arr(&alerts, "alerts")
        .iter()
        .filter(|a| s(a, "state") == "firing")
        .collect();
    let bad = !down.is_empty() || !firing.is_empty();
    Ok(Panel {
        status: if version.is_empty() {
            "Prometheus".into()
        } else {
            format!("Prometheus {version}")
        },
        tone: if bad { Tone::Bad } else { Tone::Good },
        tiles: vec![
            tile(format!("{up}/{}", active.len()), "Targets up", Tone::Plain),
            tile(
                down.len().to_string(),
                "Targets down",
                if down.is_empty() {
                    Tone::Plain
                } else {
                    Tone::Bad
                },
            ),
            tile(
                firing.len().to_string(),
                "Alerts firing",
                if firing.is_empty() {
                    Tone::Plain
                } else {
                    Tone::Bad
                },
            ),
        ],
        lists: vec![
            (
                "Targets down".into(),
                down.iter()
                    .take(8)
                    .map(|x| {
                        let l = sub(x, "labels");
                        let name = if s(l, "instance").is_empty() {
                            s(l, "job")
                        } else {
                            s(l, "instance")
                        };
                        line(&name, s(x, "health"), Tone::Bad)
                    })
                    .collect(),
            ),
            (
                "Alerts firing".into(),
                firing
                    .iter()
                    .take(8)
                    .map(|a| {
                        line(
                            &s(sub(a, "labels"), "alertname"),
                            s(sub(a, "labels"), "severity"),
                            Tone::Bad,
                        )
                    })
                    .collect(),
            ),
        ],
        note,
    })
}

pub fn reload(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<()> {
    call(t, c, Method::Post, "/-/reload", KeyAuth::None, None, NAME)
        .map(|_| ())
        .map_err(|e| {
            if e.contains("403") || e.contains("Lifecycle") {
                format!("{e} (start Prometheus with --web.enable-lifecycle to allow reloads)")
            } else {
                e
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api::fake::{Fake, config};

    #[test]
    fn counts_targets_and_alerts() {
        let fake = Fake::new()
            .on(
                Method::Get,
                "/api/v1/status/buildinfo",
                200,
                r#"{"status":"success","data":{"version":"3.1.0"}}"#,
            )
            .on(
                Method::Get,
                "/api/v1/targets",
                200,
                r#"{"status":"success","data":{"activeTargets":[
                  {"health":"up","labels":{"job":"node","instance":"a:9100"}},
                  {"health":"down","labels":{"job":"node","instance":"b:9100"}}]}}"#,
            )
            .on(
                Method::Get,
                "/api/v1/alerts",
                200,
                r#"{"status":"success","data":{"alerts":[
                  {"state":"firing","labels":{"alertname":"HighLoad","severity":"warning"}},
                  {"state":"pending","labels":{"alertname":"Other"}}]}}"#,
            );
        let p = panel(&fake, &config()).unwrap();
        assert_eq!(p.status, "Prometheus 3.1.0");
        assert_eq!(p.tiles[0].0, "1/2");
        assert_eq!(p.tiles[2].0, "1");
        assert_eq!(p.lists[0].1[0].0, "b:9100");
        assert_eq!(p.lists[1].1[0].0, "HighLoad");
    }

    #[test]
    fn reload_posts() {
        let fake = Fake::new().on(Method::Post, "/-/reload", 200, "");
        reload(&fake, &config()).unwrap();
    }
}
