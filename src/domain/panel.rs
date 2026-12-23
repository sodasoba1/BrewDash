//! What the simple applets (Blocky, Prometheus, Grafana, Numa) hand to their screen and to
//! their dashboard card: a status line, a few numbers and some short lists. Plain data only,
//! so it can be built on a worker thread; colours come from the `Tone` at draw time.
use super::api::{ApiResult, explain, net};
use crate::core::{
    config::ServiceConfig,
    http::{KeyAuth, Method, Transport},
};
use serde_json::Value;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    Good,
    Warn,
    Bad,
    #[default]
    Plain,
    Muted,
}

pub type Line = (String, String, Tone);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Panel {
    pub status: String,
    pub tone: Tone,
    /// Value, label, tone.
    pub tiles: Vec<Line>,
    /// A title and its rows (name, detail, tone).
    pub lists: Vec<(String, Vec<Line>)>,
    /// What could not be read besides the main call.
    pub note: Option<String>,
}

pub fn tile(value: impl Into<String>, label: &str, tone: Tone) -> Line {
    (value.into(), label.to_owned(), tone)
}

pub fn line(name: &str, detail: impl Into<String>, tone: Tone) -> Line {
    (name.to_owned(), detail.into(), tone)
}

/// One request; the JSON answer (`Null` for an empty body) or the explained failure.
pub fn call(
    t: &dyn Transport,
    c: &ServiceConfig,
    method: Method,
    path: &str,
    auth: KeyAuth,
    body: Option<&Value>,
    name: &str,
) -> ApiResult<Value> {
    let r = t.send(method, c, path, auth, body).map_err(net)?;
    if r.status / 100 != 2 || r.looks_like_html() {
        return Err(explain(&r, name));
    }
    if r.body.iter().all(u8::is_ascii_whitespace) {
        return Ok(Value::Null);
    }
    r.json()
        .ok_or_else(|| format!("{name} sent something that is not JSON"))
}

/// `v[key]` or `Null`.
pub fn sub<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or(&Value::Null)
}

/// `{name, count}` style entries, `name_key` and `count_key` as the app calls them.
pub fn top(v: &Value, name_key: &str, count_key: &str, tone: Tone, n: usize) -> Vec<Line> {
    super::api::list(v)
        .iter()
        .map(|o| (super::api::s(o, name_key), super::api::i(o, count_key)))
        .filter(|(name, _)| !name.is_empty())
        .take(n)
        .map(|(name, count)| (name, count.to_string(), tone))
        .collect()
}
