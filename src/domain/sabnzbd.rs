//! SABnzbd: queue, history, server statistics and actions (`/api?mode=…`).
use super::api::{ApiResult, arr, b, f, get_json, i, query_escape, s};
use crate::core::{
    config::ServiceConfig,
    http::{KeyAuth, Transport},
};
use serde_json::Value;

const NAME: &str = "SABnzbd";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QueueItem {
    pub id: String,
    pub name: String,
    pub status: String,
    pub percentage: f64,
    pub size_mb: f64,
    pub left_mb: f64,
    pub time_left: String,
    pub priority: String,
    pub category: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Queue {
    pub paused: bool,
    pub status: String,
    /// Bytes per second.
    pub speed: f64,
    pub size_left: String,
    pub time_left: String,
    pub disk_free_gb: f64,
    pub disk_total_gb: f64,
    /// Percent of the line speed, 100 when unlimited.
    pub speed_limit_percent: f64,
    pub items: Vec<QueueItem>,
    pub total: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistoryItem {
    pub id: String,
    pub name: String,
    pub status: String,
    pub bytes: f64,
    pub completed: i64,
    pub category: String,
    pub fail_message: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerStats {
    pub day: f64,
    pub week: f64,
    pub month: f64,
    pub total: f64,
    /// Bytes per day (`YYYY-MM-DD`), summed over all news servers.
    pub daily: Vec<(String, f64)>,
    pub servers: Vec<(String, f64)>,
}

fn call(t: &dyn Transport, config: &ServiceConfig, query: &str) -> ApiResult<Value> {
    let path = format!(
        "/api?{query}&output=json&apikey={}",
        query_escape(&config.api_key)
    );
    let json = get_json(t, config, &path, KeyAuth::None, NAME)?;
    if let Some(error) = json.get("error").and_then(Value::as_str) {
        return Err(format!("{NAME}: {error}"));
    }
    if json.get("status") == Some(&Value::Bool(false)) {
        return Err(format!("{NAME} refused the request"));
    }
    Ok(json)
}

pub fn queue(t: &dyn Transport, config: &ServiceConfig) -> ApiResult<Queue> {
    let json = call(t, config, "mode=queue&limit=100")?;
    Ok(parse_queue(json.get("queue").unwrap_or(&Value::Null)))
}

pub fn parse_queue(q: &Value) -> Queue {
    let items = arr(q, "slots")
        .iter()
        .map(|slot| QueueItem {
            id: s(slot, "nzo_id"),
            name: s(slot, "filename"),
            status: s(slot, "status"),
            percentage: f(slot, "percentage"),
            size_mb: f(slot, "mb"),
            left_mb: f(slot, "mbleft"),
            time_left: s(slot, "timeleft"),
            priority: s(slot, "priority"),
            category: s(slot, "cat"),
        })
        .collect::<Vec<_>>();
    let limit = s(q, "speedlimit");
    Queue {
        paused: b(q, "paused"),
        status: s(q, "status"),
        speed: f(q, "kbpersec") * 1024.,
        size_left: s(q, "sizeleft"),
        time_left: s(q, "timeleft"),
        disk_free_gb: f(q, "diskspace1"),
        disk_total_gb: f(q, "diskspacetotal1"),
        speed_limit_percent: limit.trim().parse().unwrap_or(100.),
        total: (i(q, "noofslots_total").max(0) as usize).max(items.len()),
        items,
    }
}

pub fn history(t: &dyn Transport, config: &ServiceConfig) -> ApiResult<Vec<HistoryItem>> {
    let json = call(t, config, "mode=history&limit=60")?;
    Ok(arr(json.get("history").unwrap_or(&Value::Null), "slots")
        .iter()
        .map(|slot| HistoryItem {
            id: s(slot, "nzo_id"),
            name: s(slot, "name"),
            status: s(slot, "status"),
            bytes: f(slot, "bytes"),
            completed: i(slot, "completed"),
            category: s(slot, "category"),
            fail_message: s(slot, "fail_message"),
        })
        .collect())
}

pub fn server_stats(t: &dyn Transport, config: &ServiceConfig) -> ApiResult<ServerStats> {
    let json = call(t, config, "mode=server_stats")?;
    Ok(parse_server_stats(&json))
}

pub fn parse_server_stats(json: &Value) -> ServerStats {
    let mut daily = std::collections::BTreeMap::<String, f64>::new();
    let mut servers = Vec::new();
    if let Some(map) = json.get("servers").and_then(Value::as_object) {
        for (name, server) in map {
            servers.push((name.clone(), f(server, "total")));
            if let Some(days) = server.get("daily").and_then(Value::as_object) {
                for (day, bytes) in days {
                    *daily.entry(day.clone()).or_default() += bytes.as_f64().unwrap_or(0.);
                }
            }
        }
    }
    ServerStats {
        day: f(json, "day"),
        week: f(json, "week"),
        month: f(json, "month"),
        total: f(json, "total"),
        daily: daily.into_iter().collect(),
        servers,
    }
}

/// Sums the last `days` days, oldest first, filling gaps with zero. `today` is `YYYY-MM-DD`.
pub fn last_days(stats: &ServerStats, today: time::Date, days: u32) -> Vec<(time::Date, f64)> {
    (0..days)
        .rev()
        .map(|back| {
            let date = today - time::Duration::days(back as i64);
            let key = format!(
                "{:04}-{:02}-{:02}",
                date.year(),
                u8::from(date.month()),
                date.day()
            );
            let bytes = stats
                .daily
                .iter()
                .find(|(d, _)| *d == key)
                .map_or(0., |(_, b)| *b);
            (date, bytes)
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Low,
    Normal,
    High,
    Force,
}

impl Priority {
    pub const ALL: [Self; 4] = [Self::Force, Self::High, Self::Normal, Self::Low];

    pub fn value(self) -> i32 {
        match self {
            Self::Low => -1,
            Self::Normal => 0,
            Self::High => 1,
            Self::Force => 2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Normal => "Normal",
            Self::High => "High",
            Self::Force => "Force",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    PauseAll,
    ResumeAll,
    Pause(String),
    Resume(String),
    Delete(String),
    MoveTop(String),
    MoveBottom(String),
    /// Move to a 0-based queue position.
    MoveTo(String, usize),
    /// Turn a news server on or off.
    ServerEnabled(String, bool),
    SetPriority(String, Priority),
    DeleteHistory(String),
    Retry(String),
    /// Percent of line speed; 100 removes the limit.
    SpeedLimit(u32),
    /// Pause the whole queue for this many minutes.
    PauseFor(u32),
    AddUrl(String),
    /// Download everything that failed again.
    RetryAll,
    /// "failed" or "completed": takes those lines out of the history, files stay.
    ClearHistory(&'static str),
    SetCategory(String, String),
}

impl Action {
    fn query(&self) -> String {
        let e = |v: &str| query_escape(v);
        match self {
            Self::PauseAll => "mode=pause".into(),
            Self::ResumeAll => "mode=resume".into(),
            Self::Pause(id) => format!("mode=queue&name=pause&value={}", e(id)),
            Self::Resume(id) => format!("mode=queue&name=resume&value={}", e(id)),
            Self::Delete(id) => format!("mode=queue&name=delete&del_files=1&value={}", e(id)),
            Self::MoveTop(id) => format!("mode=switch&value={}&value2=0", e(id)),
            Self::MoveBottom(id) => format!("mode=switch&value={}&value2=-1", e(id)),
            Self::MoveTo(id, position) => format!("mode=switch&value={}&value2={position}", e(id)),
            Self::ServerEnabled(name, on) => format!(
                "mode=set_config&section=servers&keyword={}&enable={}",
                e(name),
                u8::from(*on)
            ),
            Self::SetPriority(id, p) => format!(
                "mode=queue&name=priority&value={}&value2={}",
                e(id),
                p.value()
            ),
            Self::DeleteHistory(id) => {
                format!("mode=history&name=delete&del_files=1&value={}", e(id))
            }
            Self::Retry(id) => format!("mode=retry&value={}", e(id)),
            Self::SpeedLimit(p) => format!("mode=config&name=speedlimit&value={p}"),
            Self::PauseFor(minutes) => format!("mode=config&name=set_pause&value={minutes}"),
            Self::RetryAll => "mode=retry_all".into(),
            Self::ClearHistory(which) => format!("mode=history&name=delete&value={which}"),
            Self::SetCategory(id, category) => {
                format!("mode=change_cat&value={}&value2={}", e(id), e(category))
            }
            Self::AddUrl(url) => format!("mode=addurl&name={}", e(url)),
        }
    }

    pub fn done_message(&self) -> &'static str {
        match self {
            Self::PauseAll | Self::PauseFor(_) => "Queue paused",
            Self::ResumeAll => "Queue resumed",
            Self::Pause(_) => "Paused",
            Self::Resume(_) => "Resumed",
            Self::Delete(_) | Self::DeleteHistory(_) => "Deleted",
            Self::MoveTop(_) => "Moved to the top",
            Self::MoveBottom(_) => "Moved to the bottom",
            Self::MoveTo(..) => "Moved",
            Self::ServerEnabled(_, true) => "Server turned on",
            Self::ServerEnabled(_, false) => "Server turned off",
            Self::SetPriority(..) => "Priority changed",
            Self::Retry(_) => "Retrying",
            Self::SpeedLimit(_) => "Speed limit set",
            Self::AddUrl(_) => "NZB added",
            Self::RetryAll => "Retrying everything that failed",
            Self::ClearHistory(_) => "History cleared",
            Self::SetCategory(..) => "Category changed",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NewsServer {
    /// The key SABnzbd uses in its config.
    pub name: String,
    pub display: String,
    pub host: String,
    pub enabled: bool,
}

pub fn servers(t: &dyn Transport, config: &ServiceConfig) -> ApiResult<Vec<NewsServer>> {
    let json = call(t, config, "mode=get_config&section=servers")?;
    let list = json
        .pointer("/config/servers")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(list
        .iter()
        .map(|s| {
            let name = super::api::s(s, "name");
            let display = super::api::s(s, "displayname");
            NewsServer {
                display: if display.is_empty() {
                    name.clone()
                } else {
                    display
                },
                name,
                host: super::api::s(s, "host"),
                enabled: b(s, "enable"),
            }
        })
        .collect())
}

pub fn run(t: &dyn Transport, config: &ServiceConfig, action: &Action) -> ApiResult<()> {
    call(t, config, &action.query()).map(|_| ())
}

/// The categories set up in SABnzbd ("*" is its default one).
pub fn categories(t: &dyn Transport, config: &ServiceConfig) -> ApiResult<Vec<String>> {
    let json = call(t, config, "mode=get_cats")?;
    Ok(super::api::arr(&json, "categories")
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::http::Method;
    use crate::domain::api::fake::{Fake, config};

    const QUEUE: &str = r#"{"queue":{"paused":false,"status":"Downloading","kbpersec":"2048.5",
        "sizeleft":"1.2 GB","timeleft":"0:10:00","diskspace1":"337.7","diskspacetotal1":"900",
        "speedlimit":"50","noofslots_total":2,"slots":[
        {"nzo_id":"SABnzbd_nzo_1","filename":"Some.Show.S01E01","status":"Downloading",
         "percentage":"42","mb":"1000","mbleft":"580","timeleft":"0:05:00","priority":"Normal","cat":"tv"}]}}"#;

    #[test]
    fn parses_the_queue() {
        let fake = Fake::new().on(Method::Get, "/api?mode=queue", 200, QUEUE);
        let q = queue(&fake, &config()).unwrap();
        assert_eq!(q.speed, 2048.5 * 1024.);
        assert_eq!(q.speed_limit_percent, 50.);
        assert_eq!(q.total, 2);
        assert_eq!(q.items[0].id, "SABnzbd_nzo_1");
        assert_eq!(q.items[0].percentage, 42.);
    }

    #[test]
    fn actions_escape_ids_and_report_errors() {
        let fake = Fake::new().on(
            Method::Get,
            "/api?mode=queue&name=delete",
            200,
            r#"{"status":true}"#,
        );
        run(&fake, &config(), &Action::Delete("a b".into())).unwrap();
        assert!(
            fake.called(
                Method::Get,
                "/api?mode=queue&name=delete&del_files=1&value=a%20b"
            )
            .is_some()
        );
        let failing = Fake::new().on(Method::Get, "/api?mode=pause", 200, r#"{"error":"nope"}"#);
        assert_eq!(
            run(&failing, &config(), &Action::PauseAll),
            Err("SABnzbd: nope".into())
        );
    }

    #[test]
    fn sums_daily_bytes_over_servers() {
        let json: Value = serde_json::from_str(
            r#"{"day":1,"week":2,"month":3,"total":4,"servers":{
            "a":{"total":10,"daily":{"2026-11-26":100,"2026-11-27":5}},
            "b":{"total":20,"daily":{"2026-11-27":7}}}}"#,
        )
        .unwrap();
        let stats = parse_server_stats(&json);
        let days = last_days(&stats, time::macros::date!(2026 - 11 - 27), 3);
        assert_eq!(
            days.iter().map(|d| d.1).collect::<Vec<_>>(),
            [0., 100., 12.]
        );
    }

    #[test]
    fn history_and_category_actions_build_the_right_calls() {
        assert_eq!(Action::RetryAll.query(), "mode=retry_all");
        assert_eq!(
            Action::ClearHistory("failed").query(),
            "mode=history&name=delete&value=failed"
        );
        assert_eq!(
            Action::SetCategory("a b".into(), "tv&x".into()).query(),
            "mode=change_cat&value=a%20b&value2=tv%26x"
        );
        let fake = Fake::new().on(
            Method::Get,
            "/api?mode=get_cats",
            200,
            r#"{"categories":["*","movies"]}"#,
        );
        assert_eq!(categories(&fake, &config()).unwrap(), ["*", "movies"]);
    }
}
