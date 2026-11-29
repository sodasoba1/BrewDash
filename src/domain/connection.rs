//! "Test connection" for each service, with messages that say what to fix.
use super::api::{explain, net, query_escape};
use crate::core::{
    config::{ServiceConfig, ServiceKind, valid_host},
    http::{KeyAuth, Transport},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnState {
    NotConfigured,
    Testing,
    Connected {
        version: String,
        api: Option<String>,
    },
    Failed(String),
}

impl ConnState {
    pub fn label(&self) -> String {
        match self {
            Self::NotConfigured => "Not set up".into(),
            Self::Testing => "Testing…".into(),
            Self::Connected { version, api } => match api {
                Some(api) => format!("Connected · v{version} · API {api}"),
                None => format!("Connected · v{version}"),
            },
            Self::Failed(message) => message.clone(),
        }
    }

    /// For narrow places such as the Settings list: no API version.
    pub fn short_label(&self) -> String {
        match self {
            Self::Connected { version, .. } => format!("Connected · v{version}"),
            _ => self.label(),
        }
    }
}

pub fn test(t: &dyn Transport, kind: ServiceKind, config: &ServiceConfig) -> ConnState {
    if config.host.trim().is_empty() {
        return ConnState::Failed("Enter the server's IP address or hostname".into());
    }
    if !valid_host(&config.host) || config.base().is_none() {
        return ConnState::Failed("The address or base URL contains invalid characters".into());
    }
    if config.api_key.is_empty() {
        return ConnState::Failed(if kind == ServiceKind::Pihole {
            "Enter the app password (or the v5 API token)".into()
        } else {
            "Enter the API key".into()
        });
    }
    let result = match kind {
        ServiceKind::Sonarr => test_arr(t, config, true),
        ServiceKind::Radarr => test_arr(t, config, false),
        ServiceKind::Seerr => test_seerr(t, config),
        ServiceKind::Sabnzbd => test_sabnzbd(t, config),
        ServiceKind::Pihole => {
            super::pihole::test(t, config).map(|(version, label)| ConnState::Connected {
                version: label,
                api: Some(match version {
                    super::pihole::Version::V6 => "v6".into(),
                    super::pihole::Version::V5 => "v5".into(),
                }),
            })
        }
    };
    result.unwrap_or_else(ConnState::Failed)
}

fn test_arr(t: &dyn Transport, config: &ServiceConfig, sonarr: bool) -> Result<ConnState, String> {
    let name = if sonarr { "Sonarr" } else { "Radarr" };
    let v3 = t
        .get(config, "/api/v3/system/status", KeyAuth::Header)
        .map_err(net)?;
    let json = match (v3.status, v3.json()) {
        (200, Some(json)) => json,
        _ => return Err(explain(&v3, name)),
    };
    let app = json.get("appName").and_then(|v| v.as_str()).unwrap_or(name);
    if !app.eq_ignore_ascii_case(name) {
        return Err(format!("This address is {app}, not {name}"));
    }
    let version = json
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("?")
        .to_owned();
    let mut api = "v3".to_owned();
    if sonarr
        && let Ok(v5) = t.get(config, "/api/v5/system/status", KeyAuth::Header)
        && v5.status == 200
        && v5.json().is_some()
    {
        api = "v5".into();
    }
    Ok(ConnState::Connected {
        version,
        api: Some(api),
    })
}

fn test_seerr(t: &dyn Transport, config: &ServiceConfig) -> Result<ConnState, String> {
    let status = t
        .get(config, "/api/v1/status", KeyAuth::None)
        .map_err(net)?;
    let json = match (status.status, status.json()) {
        (200, Some(json)) => json,
        _ => return Err(explain(&status, "Seerr")),
    };
    let version = json
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("?")
        .to_owned();
    let me = t
        .get(config, "/api/v1/auth/me", KeyAuth::Header)
        .map_err(net)?;
    if me.status != 200 {
        return Err(explain(&me, "Seerr"));
    }
    Ok(ConnState::Connected { version, api: None })
}

fn test_sabnzbd(t: &dyn Transport, config: &ServiceConfig) -> Result<ConnState, String> {
    let version = t
        .get(config, "/api?mode=version&output=json", KeyAuth::None)
        .map_err(net)?;
    let version = match (version.status, version.json()) {
        (200, Some(json)) => json
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_owned(),
        _ => return Err(explain(&version, "SABnzbd")),
    };
    let path = format!(
        "/api?mode=queue&limit=1&output=json&apikey={}",
        query_escape(&config.api_key)
    );
    let queue = t.get(config, &path, KeyAuth::None).map_err(net)?;
    match (queue.status, queue.json()) {
        (200, Some(json)) if json.get("queue").is_some() => {
            Ok(ConnState::Connected { version, api: None })
        }
        (200, Some(json)) => Err(json
            .get("error")
            .and_then(|v| v.as_str())
            .map(|e| {
                if e.to_ascii_lowercase().contains("key") {
                    "API key rejected".to_owned()
                } else {
                    format!("SABnzbd: {e}")
                }
            })
            .unwrap_or_else(|| "SABnzbd returned an unexpected answer".into())),
        _ => Err(explain(&queue, "SABnzbd")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::http::{Method, Response};
    use crate::domain::api::fake::{Fake, config};

    fn response(status: u16, location: Option<&str>, body: &str) -> Response {
        Response {
            status,
            location: location.map(Into::into),
            content_type: String::new(),
            basic_challenge: false,
            body: body.as_bytes().to_vec(),
        }
    }

    #[test]
    fn explains_common_misconfigurations() {
        assert!(explain(&response(301, Some("https://x/"), ""), "Sonarr").contains("HTTPS"));
        assert_eq!(
            explain(&response(401, None, ""), "Sonarr"),
            "API key rejected"
        );
        assert!(explain(&response(404, None, ""), "Sonarr").contains("base URL"));
        assert!(explain(&response(200, None, "<html>"), "Sonarr").contains("web page"));
        let mut proxy = response(401, None, "");
        proxy.basic_challenge = true;
        assert!(explain(&proxy, "Radarr").contains("username"));
    }

    #[test]
    fn escapes_query_values() {
        assert_eq!(query_escape("a b&c"), "a%20b%26c");
    }

    #[test]
    fn sonarr_reports_v5_when_available() {
        let fake = Fake::new()
            .on(
                Method::Get,
                "/api/v3/system/status",
                200,
                r#"{"appName":"Sonarr","version":"4.0.1"}"#,
            )
            .on(Method::Get, "/api/v5/system/status", 200, "{}");
        assert_eq!(
            test(&fake, ServiceKind::Sonarr, &config()),
            ConnState::Connected {
                version: "4.0.1".into(),
                api: Some("v5".into())
            }
        );
    }

    #[test]
    fn detects_the_wrong_app_at_an_address() {
        let fake = Fake::new().on(
            Method::Get,
            "/api/v3/system/status",
            200,
            r#"{"appName":"Radarr","version":"5"}"#,
        );
        assert_eq!(
            test(&fake, ServiceKind::Sonarr, &config()),
            ConnState::Failed("This address is Radarr, not Sonarr".into())
        );
    }

    #[test]
    fn sabnzbd_key_errors_are_readable() {
        let fake = Fake::new()
            .on(
                Method::Get,
                "/api?mode=version",
                200,
                r#"{"version":"4.3"}"#,
            )
            .on(
                Method::Get,
                "/api?mode=queue",
                200,
                r#"{"status":false,"error":"API Key Incorrect"}"#,
            );
        assert_eq!(
            test(&fake, ServiceKind::Sabnzbd, &config()),
            ConnState::Failed("API key rejected".into())
        );
    }
}
