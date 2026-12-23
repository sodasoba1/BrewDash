//! Grafana: version, database state, dashboards and data sources. Needs a service account
//! token (Bearer). Read-only.
use super::api::{ApiResult, list, s};
use super::panel::{Panel, Tone, call, line, tile};
use crate::core::{
    config::ServiceConfig,
    http::{KeyAuth, Method, Transport},
};
use serde_json::Value;

const NAME: &str = "Grafana";

fn get(t: &dyn Transport, c: &ServiceConfig, path: &str) -> ApiResult<Value> {
    call(t, c, Method::Get, path, KeyAuth::Bearer, None, NAME)
}

fn health(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Value> {
    let v = get(t, c, "/api/health")?;
    if s(&v, "version").is_empty() {
        return Err("This address does not look like Grafana".into());
    }
    Ok(v)
}

/// The token is checked with a call that needs it.
pub fn test(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<String> {
    let h = health(t, c)?;
    get(t, c, "/api/org").map_err(|e| {
        format!("{e} (create a service account token in Grafana under Administration > Users and access)")
    })?;
    Ok(s(&h, "version"))
}

pub fn panel(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Panel> {
    let h = health(t, c)?;
    let mut note = None;
    let mut fetch = |path: &str| match get(t, c, path) {
        Ok(v) => v,
        Err(e) => {
            note = Some(e);
            Value::Null
        }
    };
    let dashboards = fetch("/api/search?type=dash-db&limit=100");
    let sources = fetch("/api/datasources");
    let ok = s(&h, "database") == "ok";
    Ok(Panel {
        status: format!("Grafana {}", s(&h, "version")),
        tone: if ok { Tone::Good } else { Tone::Bad },
        tiles: vec![
            tile(
                list(&dashboards).len().to_string(),
                "Dashboards",
                Tone::Plain,
            ),
            tile(
                list(&sources).len().to_string(),
                "Data sources",
                Tone::Plain,
            ),
            tile(
                if ok { "OK" } else { "Problem" },
                "Database",
                if ok { Tone::Good } else { Tone::Bad },
            ),
        ],
        lists: vec![
            (
                "Dashboards".into(),
                list(&dashboards)
                    .iter()
                    .take(8)
                    .map(|d| line(&s(d, "title"), s(d, "folderTitle"), Tone::Muted))
                    .collect(),
            ),
            (
                "Data sources".into(),
                list(&sources)
                    .iter()
                    .take(8)
                    .map(|d| line(&s(d, "name"), s(d, "type"), Tone::Muted))
                    .collect(),
            ),
        ],
        note,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api::fake::{Fake, config};

    #[test]
    fn lists_dashboards_and_sources() {
        let fake = Fake::new()
            .on(
                Method::Get,
                "/api/health",
                200,
                r#"{"version":"11.2.0","database":"ok"}"#,
            )
            .on(
                Method::Get,
                "/api/search?type=dash-db&limit=100",
                200,
                r#"[{"title":"Home","folderTitle":"General"}]"#,
            )
            .on(
                Method::Get,
                "/api/datasources",
                200,
                r#"[{"name":"Prom","type":"prometheus"},{"name":"Loki","type":"loki"}]"#,
            )
            .on(Method::Get, "/api/org", 200, r#"{"name":"Main"}"#);
        let p = panel(&fake, &config()).unwrap();
        assert_eq!(p.status, "Grafana 11.2.0");
        assert_eq!(p.tiles[0].0, "1");
        assert_eq!(p.tiles[1].0, "2");
        assert_eq!(test(&fake, &config()).unwrap(), "11.2.0");
    }

    #[test]
    fn a_rejected_token_is_explained() {
        let fake = Fake::new()
            .on(
                Method::Get,
                "/api/health",
                200,
                r#"{"version":"11.2.0","database":"ok"}"#,
            )
            .on(Method::Get, "/api/org", 401, "{}");
        assert!(
            test(&fake, &config())
                .unwrap_err()
                .contains("service account")
        );
    }
}
