//! What Radarr and Sonarr share: queue, history, disk space, health, commands, profiles, root
//! folders and interactive release search (`/api/v3/…`, `X-Api-Key`).
use super::api::{ApiResult, b, f, get_json, i, list, s, send_json};
use crate::core::{
    config::ServiceConfig,
    http::{KeyAuth, Method, Transport},
};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arr {
    Radarr,
    Sonarr,
}

impl Arr {
    pub fn name(self) -> &'static str {
        match self {
            Self::Radarr => "Radarr",
            Self::Sonarr => "Sonarr",
        }
    }
}

pub fn get(t: &dyn Transport, c: &ServiceConfig, app: Arr, path: &str) -> ApiResult<Value> {
    get_json(t, c, path, KeyAuth::Header, app.name())
}

pub fn send(
    t: &dyn Transport,
    c: &ServiceConfig,
    app: Arr,
    method: Method,
    path: &str,
    body: Option<&Value>,
) -> ApiResult<Value> {
    send_json(t, c, method, path, KeyAuth::Header, body, app.name())
}

/// Poster for a movie or series, resized by the server.
pub fn poster_path(id: i64) -> String {
    format!("/api/v3/mediacover/{id}/poster-250.jpg")
}

/// Image hosts lookup results point at: TMDB (Radarr) and TheTVDB (Sonarr).
pub const POSTER_HOSTS: [&str; 2] = ["https://image.tmdb.org/", "https://artworks.thetvdb.com/"];

/// A remote poster URL from lookup results (items not in the library yet).
pub fn remote_poster(item: &Value) -> Option<String> {
    item.get("images")
        .and_then(Value::as_array)?
        .iter()
        .find(|image| s(image, "coverType") == "poster")
        .map(|image| s(image, "remoteUrl"))
        .filter(|url| POSTER_HOSTS.iter().any(|host| url.starts_with(host)))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QueueRecord {
    pub id: i64,
    pub title: String,
    /// Movie or series title.
    pub media: String,
    pub media_id: i64,
    pub episode: String,
    pub status: String,
    pub state: String,
    pub size: f64,
    pub left: f64,
    pub time_left: String,
    pub quality: String,
    pub messages: Vec<String>,
}

impl QueueRecord {
    pub fn progress(&self) -> f64 {
        if self.size > 0. {
            ((self.size - self.left) / self.size).clamp(0., 1.)
        } else {
            0.
        }
    }
}

pub fn queue(t: &dyn Transport, c: &ServiceConfig, app: Arr) -> ApiResult<Vec<QueueRecord>> {
    let path = match app {
        Arr::Radarr => "/api/v3/queue?page=1&pageSize=100&includeMovie=true",
        Arr::Sonarr => "/api/v3/queue?page=1&pageSize=100&includeSeries=true&includeEpisode=true",
    };
    let json = get(t, c, app, path)?;
    Ok(list(json.get("records").unwrap_or(&Value::Null))
        .iter()
        .map(|r| {
            let media = r.get("movie").or_else(|| r.get("series"));
            let episode = r
                .get("episode")
                .map(|e| {
                    format!(
                        "S{:02}E{:02} · {}",
                        i(e, "seasonNumber"),
                        i(e, "episodeNumber"),
                        s(e, "title")
                    )
                })
                .unwrap_or_default();
            QueueRecord {
                id: i(r, "id"),
                title: s(r, "title"),
                media: media.map(|m| s(m, "title")).unwrap_or_default(),
                media_id: i(r, "movieId").max(i(r, "seriesId")),
                episode,
                status: s(r, "status"),
                state: s(r, "trackedDownloadState"),
                size: f(r, "size"),
                left: f(r, "sizeleft"),
                time_left: s(r, "timeleft"),
                quality: r
                    .pointer("/quality/quality/name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                messages: list(r.get("statusMessages").unwrap_or(&Value::Null))
                    .iter()
                    .flat_map(|m| list(m.get("messages").unwrap_or(&Value::Null)))
                    .filter_map(|m| m.as_str().map(str::to_owned))
                    .collect(),
            }
        })
        .collect())
}

pub fn remove_queue(
    t: &dyn Transport,
    c: &ServiceConfig,
    app: Arr,
    id: i64,
    blocklist: bool,
) -> ApiResult<()> {
    let path = format!("/api/v3/queue/{id}?removeFromClient=true&blocklist={blocklist}");
    send(t, c, app, Method::Delete, &path, None).map(|_| ())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistoryRecord {
    pub event: String,
    pub source: String,
    pub media: String,
    pub media_id: i64,
    pub episode: String,
    pub date: String,
    pub quality: String,
}

impl HistoryRecord {
    pub fn event_label(&self) -> &'static str {
        match self.event.as_str() {
            "grabbed" => "Grabbed",
            "downloadFolderImported" => "Imported",
            "downloadFailed" => "Failed",
            "movieFileDeleted" | "episodeFileDeleted" => "Deleted",
            "movieFileRenamed" | "episodeFileRenamed" => "Renamed",
            "downloadIgnored" => "Ignored",
            _ => "Event",
        }
    }
}

pub fn history(
    t: &dyn Transport,
    c: &ServiceConfig,
    app: Arr,
    page_size: u32,
) -> ApiResult<Vec<HistoryRecord>> {
    let extra = match app {
        Arr::Radarr => "&includeMovie=true",
        Arr::Sonarr => "&includeSeries=true&includeEpisode=true",
    };
    let path = format!(
        "/api/v3/history?page=1&pageSize={page_size}&sortKey=date&sortDirection=descending{extra}"
    );
    let json = get(t, c, app, &path)?;
    Ok(parse_history(&json))
}

pub fn parse_history(json: &Value) -> Vec<HistoryRecord> {
    // Paged endpoints wrap records; per-title ones return a plain array.
    let records = json.get("records").unwrap_or(json);
    list(records)
        .iter()
        .map(|r| {
            let media = r.get("movie").or_else(|| r.get("series"));
            HistoryRecord {
                event: s(r, "eventType"),
                source: s(r, "sourceTitle"),
                media: media.map(|m| s(m, "title")).unwrap_or_default(),
                media_id: i(r, "movieId").max(i(r, "seriesId")),
                episode: r
                    .get("episode")
                    .map(|e| format!("S{:02}E{:02}", i(e, "seasonNumber"), i(e, "episodeNumber")))
                    .unwrap_or_default(),
                date: s(r, "date"),
                quality: r
                    .pointer("/quality/quality/name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            }
        })
        .collect()
}

/// History of one movie or series, newest first.
pub fn history_for(
    t: &dyn Transport,
    c: &ServiceConfig,
    app: Arr,
    id: i64,
) -> ApiResult<Vec<HistoryRecord>> {
    let path = match app {
        Arr::Radarr => format!("/api/v3/history/movie?movieId={id}"),
        Arr::Sonarr => format!("/api/v3/history/series?seriesId={id}&includeEpisode=true"),
    };
    let mut out = parse_history(&get(t, c, app, &path)?);
    out.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(out)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Disk {
    pub path: String,
    pub label: String,
    pub free: f64,
    pub total: f64,
}

/// Space on each root folder the app stores media in. Uses the root folder's own numbers
/// when the server sends `totalSpace`; otherwise takes them from the mount the folder is on.
/// Falls back to every mount when no root folder is set.
pub fn disk_space(t: &dyn Transport, c: &ServiceConfig, app: Arr) -> ApiResult<Vec<Disk>> {
    let roots: Vec<Disk> = list(&get(t, c, app, "/api/v3/rootfolder")?)
        .iter()
        .map(|d| Disk {
            path: s(d, "path"),
            label: String::new(),
            free: f(d, "freeSpace"),
            total: f(d, "totalSpace"),
        })
        .filter(|d| !d.path.is_empty())
        .collect();
    if !roots.is_empty() && roots.iter().all(|d| d.total > 0.) {
        return Ok(roots);
    }
    let mounts: Vec<Disk> = list(&get(t, c, app, "/api/v3/diskspace")?)
        .iter()
        .map(|d| Disk {
            path: s(d, "path"),
            label: s(d, "label"),
            free: f(d, "freeSpace"),
            total: f(d, "totalSpace"),
        })
        .filter(|d| d.total > 0.)
        .collect();
    if roots.is_empty() {
        return Ok(mounts);
    }
    Ok(roots
        .into_iter()
        .filter_map(|root| {
            if root.total > 0. {
                return Some(root);
            }
            // The mount with the longest path that contains this folder.
            let mount = mounts
                .iter()
                .filter(|m| under(&root.path, &m.path))
                .max_by_key(|m| m.path.len())?;
            Some(Disk {
                free: if root.free > 0. {
                    root.free
                } else {
                    mount.free
                },
                total: mount.total,
                ..root
            })
        })
        .collect())
}

/// Whether `path` is `mount` or inside it (separators `/` or `\\`, case kept).
fn under(path: &str, mount: &str) -> bool {
    let trim = |p: &str| p.trim_end_matches(['/', '\\']).to_owned();
    let (path, mount) = (trim(path), trim(mount));
    mount.is_empty()
        || path == mount
        || path
            .strip_prefix(&mount)
            .is_some_and(|rest| rest.starts_with(['/', '\\']))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Health {
    pub source: String,
    pub level: String,
    pub message: String,
}

pub fn health(t: &dyn Transport, c: &ServiceConfig, app: Arr) -> ApiResult<Vec<Health>> {
    let json = get(t, c, app, "/api/v3/health")?;
    Ok(list(&json)
        .iter()
        .map(|h| Health {
            source: s(h, "source"),
            level: s(h, "type"),
            message: s(h, "message"),
        })
        .collect())
}

/// Starts a server task such as `RefreshMovie`, `MoviesSearch` or `MissingEpisodeSearch`.
pub fn command(t: &dyn Transport, c: &ServiceConfig, app: Arr, body: Value) -> ApiResult<()> {
    send(t, c, app, Method::Post, "/api/v3/command", Some(&body)).map(|_| ())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Release {
    pub guid: String,
    pub indexer_id: i64,
    pub indexer: String,
    pub title: String,
    pub size: f64,
    pub quality: String,
    pub age_days: i64,
    pub seeders: Option<i64>,
    pub protocol: String,
    pub rejected: bool,
    pub rejections: Vec<String>,
}

/// Interactive search. `query` is `movieId=1` or `episodeId=2` / `seriesId=3&seasonNumber=1`.
pub fn releases(
    t: &dyn Transport,
    c: &ServiceConfig,
    app: Arr,
    query: &str,
) -> ApiResult<Vec<Release>> {
    let json = get(t, c, app, &format!("/api/v3/release?{query}"))?;
    let mut out: Vec<Release> = list(&json)
        .iter()
        .map(|r| Release {
            guid: s(r, "guid"),
            indexer_id: i(r, "indexerId"),
            indexer: s(r, "indexer"),
            title: s(r, "title"),
            size: f(r, "size"),
            quality: r
                .pointer("/quality/quality/name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            age_days: i(r, "age"),
            seeders: r.get("seeders").and_then(Value::as_i64),
            protocol: s(r, "protocol"),
            rejected: b(r, "rejected"),
            rejections: list(r.get("rejections").unwrap_or(&Value::Null))
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
        })
        .collect();
    // Approved releases first, keeping the server's ranking within each group.
    out.sort_by_key(|r| r.rejected);
    Ok(out)
}

pub fn grab(t: &dyn Transport, c: &ServiceConfig, app: Arr, release: &Release) -> ApiResult<()> {
    let body = json!({ "guid": release.guid, "indexerId": release.indexer_id });
    send(t, c, app, Method::Post, "/api/v3/release", Some(&body)).map(|_| ())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub id: i64,
    pub name: String,
}

pub fn quality_profiles(t: &dyn Transport, c: &ServiceConfig, app: Arr) -> ApiResult<Vec<Choice>> {
    let json = get(t, c, app, "/api/v3/qualityprofile")?;
    Ok(list(&json)
        .iter()
        .map(|p| Choice {
            id: i(p, "id"),
            name: s(p, "name"),
        })
        .collect())
}

pub fn root_folders(t: &dyn Transport, c: &ServiceConfig, app: Arr) -> ApiResult<Vec<String>> {
    let json = get(t, c, app, "/api/v3/rootfolder")?;
    Ok(list(&json).iter().map(|r| s(r, "path")).collect())
}

/// Fetches an item, flips `monitored`, and saves it back (PUT needs the whole resource).
pub fn set_monitored(
    t: &dyn Transport,
    c: &ServiceConfig,
    app: Arr,
    resource: &str,
    id: i64,
    monitored: bool,
) -> ApiResult<()> {
    let path = format!("/api/v3/{resource}/{id}");
    let mut item = get(t, c, app, &path)?;
    item["monitored"] = Value::Bool(monitored);
    send(t, c, app, Method::Put, &path, Some(&item)).map(|_| ())
}

/// Changes the quality profile of one movie or series. Files already there stay as they are.
pub fn set_quality(
    t: &dyn Transport,
    c: &ServiceConfig,
    app: Arr,
    id: i64,
    profile: i64,
) -> ApiResult<()> {
    let (path, ids) = match app {
        Arr::Radarr => ("/api/v3/movie/editor", "movieIds"),
        Arr::Sonarr => ("/api/v3/series/editor", "seriesIds"),
    };
    let body = serde_json::json!({ ids: [id], "qualityProfileId": profile });
    send(t, c, app, Method::Put, path, Some(&body)).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api::fake::{Fake, config};

    #[test]
    fn disks_follow_root_folders_and_borrow_totals_from_their_mount() {
        let fake = Fake::new()
            .on(
                Method::Get,
                "/api/v3/rootfolder",
                200,
                r#"[{"path":"/media/movies/","freeSpace":5},{"path":"/srv/films"}]"#,
            )
            .on(
                Method::Get,
                "/api/v3/diskspace",
                200,
                r#"[{"path":"/","freeSpace":1,"totalSpace":10},
                    {"path":"/media","freeSpace":6,"totalSpace":100},
                    {"path":"/media/movies-old","freeSpace":2,"totalSpace":50}]"#,
            );
        let disks = disk_space(&fake, &config(), Arr::Radarr).unwrap();
        assert_eq!(disks.len(), 2);
        assert_eq!((disks[0].free, disks[0].total), (5., 100.));
        assert_eq!((disks[1].free, disks[1].total), (1., 10.));
        assert!(under("/media/movies", "/media"));
        assert!(!under("/media/movies-old", "/media/movies"));
    }

    #[test]
    fn remote_posters_come_from_tmdb_or_thetvdb_only() {
        let item = |url: &str| {
            serde_json::json!({"images": [{"coverType": "banner", "remoteUrl": "https://image.tmdb.org/b.jpg"},
                {"coverType": "poster", "remoteUrl": url}]})
        };
        let tvdb = "https://artworks.thetvdb.com/banners/posters/1.jpg";
        assert_eq!(remote_poster(&item(tvdb)).as_deref(), Some(tvdb));
        let tmdb = "https://image.tmdb.org/t/p/original/p.jpg";
        assert_eq!(remote_poster(&item(tmdb)).as_deref(), Some(tmdb));
        assert_eq!(remote_poster(&item("https://example.com/p.jpg")), None);
    }

    #[test]
    fn parses_queue_records_with_episode_labels() {
        let fake = Fake::new().on(
            Method::Get,
            "/api/v3/queue",
            200,
            r#"{"records":[{"id":7,"title":"Show.S01E02","seriesId":3,"size":100,"sizeleft":25,
            "series":{"title":"Show"},"episode":{"seasonNumber":1,"episodeNumber":2,"title":"Two"},
            "quality":{"quality":{"name":"HDTV-1080p"}},
            "statusMessages":[{"messages":["Not an upgrade"]}]}]}"#,
        );
        let q = queue(&fake, &config(), Arr::Sonarr).unwrap();
        assert_eq!(q[0].media, "Show");
        assert_eq!(q[0].episode, "S01E02 · Two");
        assert_eq!(q[0].progress(), 0.75);
        assert_eq!(q[0].messages, ["Not an upgrade"]);
    }

    #[test]
    fn monitor_toggle_round_trips_the_resource() {
        let fake = Fake::new()
            .on(
                Method::Get,
                "/api/v3/movie/5",
                200,
                r#"{"id":5,"monitored":false,"title":"X"}"#,
            )
            .on(Method::Put, "/api/v3/movie/5", 202, "{}");
        set_monitored(&fake, &config(), Arr::Radarr, "movie", 5, true).unwrap();
        let body = fake
            .called(Method::Put, "/api/v3/movie/5")
            .unwrap()
            .unwrap();
        assert_eq!(body["monitored"], true);
        assert_eq!(body["title"], "X");
    }

    #[test]
    fn releases_put_approved_first() {
        let fake = Fake::new().on(
            Method::Get,
            "/api/v3/release",
            200,
            r#"[{"guid":"a","title":"A","rejected":true,"rejections":["Size"]},
                {"guid":"b","title":"B","rejected":false,"seeders":4}]"#,
        );
        let r = releases(&fake, &config(), Arr::Radarr, "movieId=1").unwrap();
        assert_eq!(r[0].guid, "b");
        assert_eq!(r[0].seeders, Some(4));
        assert_eq!(r[1].rejections, ["Size"]);
    }

    #[test]
    fn quality_changes_go_through_the_editor() {
        for (app, path) in [
            (Arr::Radarr, "/api/v3/movie/editor"),
            (Arr::Sonarr, "/api/v3/series/editor"),
        ] {
            let fake = Fake::new().on(Method::Put, path, 202, "[]");
            set_quality(&fake, &config(), app, 7, 4).unwrap();
            assert!(fake.called(Method::Put, path).is_some());
        }
    }
}
