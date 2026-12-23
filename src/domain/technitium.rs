//! Technitium DNS Server: the day's numbers, top lists and pausing blocking for a while. The
//! API token goes in a `Authorization: Bearer` header (Technitium 15 and later; older versions
//! take it as a query parameter, which BrewDash does not use). Every answer is HTTP 200 with a
//! `status` of `ok`, `error` or `invalid-token`.
use super::api::{ApiResult, i, list, net, s};
use crate::core::{
    config::ServiceConfig,
    http::{KeyAuth, Method, Transport},
};
use serde_json::Value;

const NAME: &str = "Technitium DNS";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub queries: i64,
    pub blocked: i64,
    pub percent: f64,
    pub clients: i64,
    pub cached: i64,
    pub blocking: bool,
    pub version: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Overview {
    pub summary: Summary,
    /// (all queries, blocked) per hour of the last day, oldest first.
    pub history: Vec<(i64, i64)>,
    pub top_queried: Vec<(String, i64)>,
    pub top_blocked: Vec<(String, i64)>,
    pub top_clients: Vec<(String, i64)>,
}

/// One call. The answer's `response` object, or the explained failure.
fn call(t: &dyn Transport, c: &ServiceConfig, path: &str) -> ApiResult<Value> {
    let r = t
        .send(Method::Get, c, path, KeyAuth::Bearer, None)
        .map_err(net)?;
    if r.status / 100 != 2 || r.looks_like_html() {
        return Err(super::api::explain(&r, NAME));
    }
    let v = r
        .json()
        .ok_or_else(|| format!("{NAME} sent something that is not JSON"))?;
    match s(&v, "status").as_str() {
        "ok" => Ok(v.get("response").cloned().unwrap_or(Value::Null)),
        "invalid-token" => Err("Token rejected: create an API token in Technitium (Administration > Sessions) and enter it".into()),
        "2fa-required" => Err("This account needs two-factor sign-in: use an API token instead".into()),
        _ => {
            let message = s(&v, "errorMessage");
            Err(if message.is_empty() {
                format!("{NAME} reported an error")
            } else {
                format!("{NAME}: {message}")
            })
        }
    }
}

/// Connection test: the version, from a call that needs the token.
pub fn test(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<String> {
    let settings = call(t, c, "/api/settings/get")?;
    let version = s(&settings, "version");
    if version.is_empty() {
        return Err("This address does not look like Technitium DNS Server".into());
    }
    Ok(version)
}

fn named(v: Option<&Value>) -> Vec<(String, i64)> {
    list(v.unwrap_or(&Value::Null))
        .iter()
        .map(|o| (s(o, "name"), i(o, "hits")))
        .filter(|(n, _)| !n.is_empty())
        .collect()
}

/// The series of the chart dataset called `label`.
fn series(chart: &Value, label: &str) -> Vec<i64> {
    list(chart.get("datasets").unwrap_or(&Value::Null))
        .iter()
        .find(|d| s(d, "label") == label)
        .map(|d| {
            list(d.get("data").unwrap_or(&Value::Null))
                .iter()
                .map(|n| n.as_i64().unwrap_or(0))
                .collect()
        })
        .unwrap_or_default()
}

pub fn overview(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Overview> {
    let stats = call(t, c, "/api/dashboard/stats/get?type=LastDay")?;
    let settings = call(t, c, "/api/settings/get")?;
    let totals = stats.get("stats").cloned().unwrap_or(Value::Null);
    let queries = i(&totals, "totalQueries");
    let blocked = i(&totals, "totalBlocked");
    let chart = stats.get("mainChartData").cloned().unwrap_or(Value::Null);
    let all = series(&chart, "Total");
    let blocks = series(&chart, "Blocked");
    Ok(Overview {
        summary: Summary {
            queries,
            blocked,
            percent: if queries > 0 {
                blocked as f64 * 100. / queries as f64
            } else {
                0.
            },
            clients: i(&totals, "totalClients"),
            cached: i(&totals, "totalCached"),
            blocking: settings
                .get("enableBlocking")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            version: s(&settings, "version"),
        },
        history: all
            .iter()
            .enumerate()
            .map(|(n, q)| (*q, blocks.get(n).copied().unwrap_or(0)))
            .collect(),
        top_queried: named(stats.get("topDomains")),
        top_blocked: named(stats.get("topBlockedDomains")),
        top_clients: named(stats.get("topClients")),
    })
}

/// Turns block lists off for `minutes` (they come back on by themselves).
pub fn pause_blocking(t: &dyn Transport, c: &ServiceConfig, minutes: u32) -> ApiResult<()> {
    call(
        t,
        c,
        &format!("/api/settings/temporaryDisableBlocking?minutes={minutes}"),
    )
    .map(|_| ())
}

pub fn set_blocking(t: &dyn Transport, c: &ServiceConfig, on: bool) -> ApiResult<()> {
    call(t, c, &format!("/api/settings/set?enableBlocking={on}")).map(|_| ())
}

/// Downloads the block lists again.
pub fn refresh_lists(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<()> {
    call(t, c, "/api/settings/forceUpdateBlockLists").map(|_| ())
}

pub fn clear_cache(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<()> {
    call(t, c, "/api/cache/flush").map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api::fake::{Fake, config};

    fn stats() -> &'static str {
        r#"{"status":"ok","response":{"stats":{"totalQueries":2000,"totalBlocked":500,"totalClients":6,"totalCached":900},
            "mainChartData":{"labels":["a","b","c"],"datasets":[
              {"label":"Total","data":[10,20,30]},{"label":"No Error","data":[9,9,9]},{"label":"Blocked","data":[1,2]}]},
            "topClients":[{"name":"192.168.1.40","hits":900,"rateLimited":false}],
            "topDomains":[{"name":"a.example","hits":40}],
            "topBlockedDomains":[{"name":"ads.example","hits":25}]}}"#
    }

    #[test]
    fn reads_stats_and_settings() {
        let fake = Fake::new()
            .on(
                Method::Get,
                "/api/dashboard/stats/get?type=LastDay",
                200,
                stats(),
            )
            .on(
                Method::Get,
                "/api/settings/get",
                200,
                r#"{"status":"ok","response":{"version":"15.5","enableBlocking":false}}"#,
            );
        let o = overview(&fake, &config()).unwrap();
        assert_eq!(o.summary.queries, 2000);
        assert_eq!(o.summary.percent, 25.);
        assert_eq!(o.summary.clients, 6);
        assert!(!o.summary.blocking);
        assert_eq!(o.summary.version, "15.5");
        assert_eq!(o.history, vec![(10, 1), (20, 2), (30, 0)]);
        assert_eq!(o.top_queried, vec![("a.example".into(), 40)]);
        assert_eq!(o.top_clients, vec![("192.168.1.40".into(), 900)]);
    }

    #[test]
    fn a_rejected_token_is_explained_even_with_http_200() {
        let fake = Fake::new().on(
            Method::Get,
            "/api/settings/get",
            200,
            r#"{"status":"invalid-token"}"#,
        );
        assert!(
            test(&fake, &config())
                .unwrap_err()
                .starts_with("Token rejected")
        );
        let other = Fake::new().on(
            Method::Get,
            "/api/settings/get",
            200,
            r#"{"status":"ok","response":{}}"#,
        );
        assert!(test(&other, &config()).unwrap_err().contains("Technitium"));
    }

    #[test]
    fn pausing_sends_minutes() {
        let fake = Fake::new().on(
            Method::Get,
            "/api/settings/temporaryDisableBlocking?minutes=30",
            200,
            r#"{"status":"ok","response":{}}"#,
        );
        pause_blocking(&fake, &config(), 30).unwrap();
        assert!(
            fake.called(
                Method::Get,
                "/api/settings/temporaryDisableBlocking?minutes=30"
            )
            .is_some()
        );
    }
}
