//! Sonarr: series, seasons, episodes, calendar, wanted, lookup and adding series.
use super::api::{ApiResult, b, f, i, list, query_escape, s};
use super::arr::{self, Arr, Choice};
use crate::core::{
    config::ServiceConfig,
    http::{Method, Transport},
};
use serde_json::{Value, json};

const APP: Arr = Arr::Sonarr;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Season {
    pub number: i64,
    pub monitored: bool,
    pub episodes: i64,
    pub files: i64,
    pub total: i64,
    pub size: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Series {
    pub id: i64,
    pub tvdb_id: i64,
    pub tmdb_id: i64,
    pub title: String,
    pub sort_title: String,
    pub year: i64,
    pub quality_profile: i64,
    pub monitored: bool,
    pub status: String,
    pub network: String,
    pub overview: String,
    pub genres: Vec<String>,
    /// Age rating as Sonarr has it (its metadata is US ratings, e.g. "TV-MA").
    pub certification: String,
    /// Minutes per episode.
    pub runtime: i64,
    pub episode_files: i64,
    pub episodes: i64,
    pub size_on_disk: f64,
    pub seasons: Vec<Season>,
    pub rating: f64,
    pub remote_poster: Option<String>,
    pub raw: Value,
}

impl Series {
    pub fn poster(&self) -> Option<String> {
        (self.id > 0).then(|| arr::poster_path(self.id))
    }

    pub fn complete(&self) -> bool {
        self.episodes > 0 && self.episode_files >= self.episodes
    }
}

pub fn parse_series(m: &Value) -> Series {
    let stats = m.get("statistics").unwrap_or(&Value::Null);
    let mut seasons: Vec<Season> = list(m.get("seasons").unwrap_or(&Value::Null))
        .iter()
        .map(|season| {
            let st = season.get("statistics").unwrap_or(&Value::Null);
            Season {
                number: i(season, "seasonNumber"),
                monitored: b(season, "monitored"),
                episodes: i(st, "episodeCount"),
                files: i(st, "episodeFileCount"),
                total: i(st, "totalEpisodeCount"),
                size: f(st, "sizeOnDisk"),
            }
        })
        .collect();
    // Specials (season 0) go last, as in Sonarr's web UI.
    seasons.sort_by_key(|s| if s.number == 0 { i64::MAX } else { s.number });
    Series {
        id: i(m, "id"),
        tvdb_id: i(m, "tvdbId"),
        tmdb_id: i(m, "tmdbId"),
        title: s(m, "title"),
        sort_title: s(m, "sortTitle"),
        year: i(m, "year"),
        quality_profile: i(m, "qualityProfileId"),
        monitored: b(m, "monitored"),
        status: s(m, "status"),
        network: s(m, "network"),
        overview: s(m, "overview"),
        genres: list(m.get("genres").unwrap_or(&Value::Null))
            .iter()
            .filter_map(|g| g.as_str().map(str::to_owned))
            .collect(),
        certification: s(m, "certification"),
        runtime: i(m, "runtime"),
        episode_files: i(stats, "episodeFileCount"),
        episodes: i(stats, "episodeCount"),
        size_on_disk: f(stats, "sizeOnDisk"),
        seasons,
        rating: m
            .pointer("/ratings/value")
            .and_then(Value::as_f64)
            .unwrap_or(0.),
        remote_poster: arr::remote_poster(m),
        raw: m.clone(),
    }
}

pub fn series(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Vec<Series>> {
    let json = arr::get(t, c, APP, "/api/v3/series")?;
    Ok(list(&json).iter().map(parse_series).collect())
}

pub fn one(t: &dyn Transport, c: &ServiceConfig, id: i64) -> ApiResult<Series> {
    arr::get(t, c, APP, &format!("/api/v3/series/{id}")).map(|m| parse_series(&m))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Episode {
    pub id: i64,
    pub series_id: i64,
    pub series: String,
    pub season: i64,
    pub number: i64,
    pub title: String,
    pub air_date_utc: String,
    pub has_file: bool,
    pub monitored: bool,
    pub overview: String,
    pub quality: String,
}

impl Episode {
    pub fn code(&self) -> String {
        format!("S{:02}E{:02}", self.season, self.number)
    }
}

pub fn parse_episode(e: &Value) -> Episode {
    Episode {
        id: i(e, "id"),
        series_id: i(e, "seriesId"),
        series: e
            .pointer("/series/title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        season: i(e, "seasonNumber"),
        number: i(e, "episodeNumber"),
        title: s(e, "title"),
        air_date_utc: s(e, "airDateUtc"),
        has_file: b(e, "hasFile"),
        monitored: b(e, "monitored"),
        overview: s(e, "overview"),
        quality: e
            .pointer("/episodeFile/quality/quality/name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    }
}

pub fn episodes(t: &dyn Transport, c: &ServiceConfig, series_id: i64) -> ApiResult<Vec<Episode>> {
    let path = format!("/api/v3/episode?seriesId={series_id}&includeEpisodeFile=true");
    let json = arr::get(t, c, APP, &path)?;
    let mut out: Vec<Episode> = list(&json).iter().map(parse_episode).collect();
    out.sort_by_key(|e| (e.season, e.number));
    Ok(out)
}

pub fn calendar(
    t: &dyn Transport,
    c: &ServiceConfig,
    start: &str,
    end: &str,
) -> ApiResult<Vec<Episode>> {
    let path = format!(
        "/api/v3/calendar?start={}&end={}&unmonitored=false&includeSeries=true",
        query_escape(start),
        query_escape(end)
    );
    let json = arr::get(t, c, APP, &path)?;
    Ok(list(&json).iter().map(parse_episode).collect())
}

pub fn missing(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Vec<Episode>> {
    let json = arr::get(
        t,
        c,
        APP,
        "/api/v3/wanted/missing?page=1&pageSize=100&sortKey=episodes.airDateUtc&sortDirection=descending&includeSeries=true&monitored=true",
    )?;
    Ok(list(json.get("records").unwrap_or(&Value::Null))
        .iter()
        .map(parse_episode)
        .collect())
}

pub fn lookup(t: &dyn Transport, c: &ServiceConfig, term: &str) -> ApiResult<Vec<Series>> {
    let path = format!("/api/v3/series/lookup?term={}", query_escape(term));
    let json = arr::get(t, c, APP, &path)?;
    Ok(list(&json).iter().map(parse_series).collect())
}

pub fn add(
    t: &dyn Transport,
    c: &ServiceConfig,
    found: &Series,
    profile: &Choice,
    root: &str,
    search: bool,
) -> ApiResult<Series> {
    let mut body = found.raw.clone();
    if !body.is_object() {
        body = json!({ "title": found.title, "tvdbId": found.tvdb_id });
    }
    body["qualityProfileId"] = json!(profile.id);
    body["rootFolderPath"] = json!(root);
    body["monitored"] = json!(true);
    body["seasonFolder"] = json!(true);
    body["addOptions"] = json!({
        "monitor": "all",
        "searchForMissingEpisodes": search,
        "searchForCutoffUnmetEpisodes": false
    });
    // Sonarr v3 still has language profiles and rejects a series without one; v4 and v5
    // removed them (the endpoint is gone or empty).
    if body
        .get("languageProfileId")
        .is_none_or(|v| v.as_i64().unwrap_or(0) == 0)
        && let Ok(profiles) = arr::get(t, c, APP, "/api/v3/languageprofile")
        && let Some(id) = profiles
            .get(0)
            .and_then(|p| p.get("id"))
            .and_then(Value::as_i64)
    {
        body["languageProfileId"] = json!(id);
    }
    let saved = arr::send(t, c, APP, Method::Post, "/api/v3/series", Some(&body))?;
    Ok(parse_series(&saved))
}

/// The server's major version (3, 4, 5 …) from `/api/v3/system/status`.
pub fn major_version(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<u32> {
    let status = arr::get(t, c, APP, "/api/v3/system/status")?;
    Ok(super::api::s(&status, "version")
        .split('.')
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0))
}

pub fn monitor_episodes(
    t: &dyn Transport,
    c: &ServiceConfig,
    ids: &[i64],
    monitored: bool,
) -> ApiResult<()> {
    let body = json!({ "episodeIds": ids, "monitored": monitored });
    arr::send(
        t,
        c,
        APP,
        Method::Put,
        "/api/v3/episode/monitor",
        Some(&body),
    )
    .map(|_| ())
}

/// Monitors or unmonitors one season by saving the series with that season flipped.
pub fn monitor_season(
    t: &dyn Transport,
    c: &ServiceConfig,
    series_id: i64,
    season: i64,
    monitored: bool,
) -> ApiResult<()> {
    let path = format!("/api/v3/series/{series_id}");
    let mut item = arr::get(t, c, APP, &path)?;
    if let Some(seasons) = item.get_mut("seasons").and_then(Value::as_array_mut) {
        for s in seasons {
            if s.get("seasonNumber").and_then(Value::as_i64) == Some(season) {
                s["monitored"] = Value::Bool(monitored);
            }
        }
    }
    arr::send(t, c, APP, Method::Put, &path, Some(&item)).map(|_| ())
}

pub fn search_episodes(t: &dyn Transport, c: &ServiceConfig, ids: &[i64]) -> ApiResult<()> {
    arr::command(
        t,
        c,
        APP,
        json!({ "name": "EpisodeSearch", "episodeIds": ids }),
    )
}

pub fn search_season(
    t: &dyn Transport,
    c: &ServiceConfig,
    series: i64,
    season: i64,
) -> ApiResult<()> {
    arr::command(
        t,
        c,
        APP,
        json!({ "name": "SeasonSearch", "seriesId": series, "seasonNumber": season }),
    )
}

pub fn search_series(t: &dyn Transport, c: &ServiceConfig, series: i64) -> ApiResult<()> {
    arr::command(
        t,
        c,
        APP,
        json!({ "name": "SeriesSearch", "seriesId": series }),
    )
}

pub fn delete(t: &dyn Transport, c: &ServiceConfig, id: i64, files: bool) -> ApiResult<()> {
    let path = format!("/api/v3/series/{id}?deleteFiles={files}&addImportListExclusion=false");
    arr::send(t, c, APP, Method::Delete, &path, None).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api::fake::{Fake, config};

    #[test]
    fn parses_series_and_puts_specials_last() {
        let fake = Fake::new().on(
            Method::Get,
            "/api/v3/series",
            200,
            r#"[{"id":3,"title":"Show","statistics":{"episodeFileCount":5,"episodeCount":5,"sizeOnDisk":10},
            "seasons":[{"seasonNumber":0,"monitored":false},{"seasonNumber":2,"monitored":true},
                       {"seasonNumber":1,"monitored":true,"statistics":{"episodeCount":3,"episodeFileCount":2}}]}]"#,
        );
        let list = series(&fake, &config()).unwrap();
        assert!(list[0].complete());
        assert_eq!(
            list[0].seasons.iter().map(|s| s.number).collect::<Vec<_>>(),
            [1, 2, 0]
        );
        assert_eq!(list[0].seasons[0].files, 2);
    }

    #[test]
    fn episodes_sort_and_format() {
        let fake = Fake::new().on(
            Method::Get,
            "/api/v3/episode",
            200,
            r#"[{"id":2,"seasonNumber":1,"episodeNumber":2},{"id":1,"seasonNumber":1,"episodeNumber":1,"hasFile":true}]"#,
        );
        let e = episodes(&fake, &config(), 3).unwrap();
        assert_eq!(e[0].code(), "S01E01");
        assert!(e[0].has_file);
    }

    #[test]
    fn season_monitoring_edits_only_that_season() {
        let fake = Fake::new()
            .on(
                Method::Get,
                "/api/v3/series/3",
                200,
                r#"{"id":3,"seasons":[{"seasonNumber":1,"monitored":true},{"seasonNumber":2,"monitored":true}]}"#,
            )
            .on(Method::Put, "/api/v3/series/3", 202, "{}");
        monitor_season(&fake, &config(), 3, 2, false).unwrap();
        let body = fake
            .called(Method::Put, "/api/v3/series/3")
            .unwrap()
            .unwrap();
        assert_eq!(body["seasons"][0]["monitored"], true);
        assert_eq!(body["seasons"][1]["monitored"], false);
    }
}
