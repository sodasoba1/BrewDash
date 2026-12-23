//! Radarr: movie library, calendar, lookup and adding movies.
use super::api::{ApiResult, b, f, i, list, query_escape, s};
use super::arr::{self, Arr, Choice};
use crate::core::{
    config::ServiceConfig,
    http::{Method, Transport},
};
use serde_json::{Value, json};

const APP: Arr = Arr::Radarr;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Movie {
    pub id: i64,
    pub tmdb_id: i64,
    pub title: String,
    pub sort_title: String,
    pub year: i64,
    pub quality_profile: i64,
    pub monitored: bool,
    pub has_file: bool,
    pub size_on_disk: f64,
    pub status: String,
    pub overview: String,
    pub runtime: i64,
    pub genres: Vec<String>,
    pub certification: String,
    pub studio: String,
    pub added: String,
    pub in_cinemas: String,
    pub digital_release: String,
    pub physical_release: String,
    pub rating: f64,
    pub file_quality: String,
    pub file_name: String,
    pub remote_poster: Option<String>,
    pub raw: Value,
}

impl Movie {
    pub fn poster(&self) -> Option<String> {
        (self.id > 0).then(|| arr::poster_path(self.id))
    }

    /// "Downloaded", "Missing", "Unmonitored" or "Not released".
    pub fn state(&self) -> &'static str {
        if self.has_file {
            "Downloaded"
        } else if !self.monitored {
            "Unmonitored"
        } else if self.status == "announced" {
            "Not released"
        } else {
            "Missing"
        }
    }
}

pub fn parse_movie(m: &Value) -> Movie {
    Movie {
        id: i(m, "id"),
        tmdb_id: i(m, "tmdbId"),
        title: s(m, "title"),
        sort_title: s(m, "sortTitle"),
        year: i(m, "year"),
        quality_profile: i(m, "qualityProfileId"),
        monitored: b(m, "monitored"),
        has_file: b(m, "hasFile"),
        size_on_disk: f(m, "sizeOnDisk"),
        status: s(m, "status"),
        overview: s(m, "overview"),
        runtime: i(m, "runtime"),
        genres: list(m.get("genres").unwrap_or(&Value::Null))
            .iter()
            .filter_map(|g| g.as_str().map(str::to_owned))
            .collect(),
        certification: s(m, "certification"),
        studio: s(m, "studio"),
        added: s(m, "added"),
        in_cinemas: s(m, "inCinemas"),
        digital_release: s(m, "digitalRelease"),
        physical_release: s(m, "physicalRelease"),
        rating: m
            .pointer("/ratings/imdb/value")
            .or_else(|| m.pointer("/ratings/tmdb/value"))
            .and_then(Value::as_f64)
            .unwrap_or(0.),
        file_quality: m
            .pointer("/movieFile/quality/quality/name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        file_name: m
            .pointer("/movieFile/relativePath")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        remote_poster: arr::remote_poster(m),
        raw: m.clone(),
    }
}

pub fn movies(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Vec<Movie>> {
    let json = arr::get(t, c, APP, "/api/v3/movie")?;
    Ok(list(&json).iter().map(parse_movie).collect())
}

pub fn movie(t: &dyn Transport, c: &ServiceConfig, id: i64) -> ApiResult<Movie> {
    arr::get(t, c, APP, &format!("/api/v3/movie/{id}")).map(|m| parse_movie(&m))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    pub movies: usize,
    pub downloaded: usize,
    pub missing: usize,
    pub on_disk: f64,
}

pub fn stats(movies: &[Movie]) -> Stats {
    Stats {
        movies: movies.len(),
        downloaded: movies.iter().filter(|m| m.has_file).count(),
        missing: movies
            .iter()
            .filter(|m| m.monitored && !m.has_file && m.status != "announced")
            .count(),
        on_disk: movies.iter().map(|m| m.size_on_disk).sum(),
    }
}

/// Movies with a cinema, digital or physical release in `[start, end)` (RFC 3339 dates).
pub fn calendar(
    t: &dyn Transport,
    c: &ServiceConfig,
    start: &str,
    end: &str,
) -> ApiResult<Vec<Movie>> {
    let path = format!(
        "/api/v3/calendar?start={}&end={}&unmonitored=false",
        query_escape(start),
        query_escape(end)
    );
    let json = arr::get(t, c, APP, &path)?;
    Ok(list(&json).iter().map(parse_movie).collect())
}

pub fn missing(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Vec<Movie>> {
    let json = arr::get(
        t,
        c,
        APP,
        "/api/v3/wanted/missing?page=1&pageSize=100&sortKey=movieMetadata.sortTitle&sortDirection=ascending&monitored=true",
    )?;
    Ok(list(json.get("records").unwrap_or(&Value::Null))
        .iter()
        .map(parse_movie)
        .collect())
}

pub fn lookup(t: &dyn Transport, c: &ServiceConfig, term: &str) -> ApiResult<Vec<Movie>> {
    let path = format!("/api/v3/movie/lookup?term={}", query_escape(term));
    let json = arr::get(t, c, APP, &path)?;
    Ok(list(&json).iter().map(parse_movie).collect())
}

pub fn add(
    t: &dyn Transport,
    c: &ServiceConfig,
    found: &Movie,
    profile: &Choice,
    root: &str,
    search: bool,
) -> ApiResult<Movie> {
    let mut body = found.raw.clone();
    if !body.is_object() {
        body = json!({ "title": found.title, "tmdbId": found.tmdb_id, "year": found.year });
    }
    body["qualityProfileId"] = json!(profile.id);
    body["rootFolderPath"] = json!(root);
    body["monitored"] = json!(true);
    body["minimumAvailability"] = json!("released");
    body["addOptions"] = json!({ "searchForMovie": search });
    let saved = arr::send(t, c, APP, Method::Post, "/api/v3/movie", Some(&body))?;
    Ok(parse_movie(&saved))
}

pub fn search(t: &dyn Transport, c: &ServiceConfig, ids: &[i64]) -> ApiResult<()> {
    arr::command(
        t,
        c,
        APP,
        json!({ "name": "MoviesSearch", "movieIds": ids }),
    )
}

pub fn delete(t: &dyn Transport, c: &ServiceConfig, id: i64, files: bool) -> ApiResult<()> {
    let path = format!("/api/v3/movie/{id}?deleteFiles={files}&addImportExclusion=false");
    arr::send(t, c, APP, Method::Delete, &path, None).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api::fake::{Fake, config};

    const MOVIES: &str = r#"[
      {"id":1,"title":"A","year":2020,"monitored":true,"hasFile":true,"sizeOnDisk":1000,"status":"released",
       "ratings":{"imdb":{"value":7.5}},"movieFile":{"quality":{"quality":{"name":"Bluray-1080p"}}}},
      {"id":2,"title":"B","year":2024,"monitored":true,"hasFile":false,"status":"released"},
      {"id":3,"title":"C","year":2027,"monitored":true,"hasFile":false,"status":"announced"},
      {"id":4,"title":"D","year":2001,"monitored":false,"hasFile":false,"status":"released"}]"#;

    #[test]
    fn library_stats_match_the_web_ui() {
        let fake = Fake::new().on(Method::Get, "/api/v3/movie", 200, MOVIES);
        let movies = movies(&fake, &config()).unwrap();
        assert_eq!(
            stats(&movies),
            Stats {
                movies: 4,
                downloaded: 1,
                missing: 1,
                on_disk: 1000.
            }
        );
        assert_eq!(movies[0].rating, 7.5);
        assert_eq!(movies[0].file_quality, "Bluray-1080p");
        assert_eq!(movies[2].state(), "Not released");
        assert_eq!(movies[3].state(), "Unmonitored");
    }

    #[test]
    fn adding_sends_profile_root_and_search_flag() {
        let fake = Fake::new().on(
            Method::Post,
            "/api/v3/movie",
            201,
            r#"{"id":9,"title":"New"}"#,
        );
        let found = parse_movie(&serde_json::json!({"title":"New","tmdbId":42,"year":2025}));
        let profile = Choice {
            id: 4,
            name: "HD".into(),
        };
        let saved = add(&fake, &config(), &found, &profile, "/movies", true).unwrap();
        assert_eq!(saved.id, 9);
        let body = fake.called(Method::Post, "/api/v3/movie").unwrap().unwrap();
        assert_eq!(body["tmdbId"], 42);
        assert_eq!(body["qualityProfileId"], 4);
        assert_eq!(body["rootFolderPath"], "/movies");
        assert_eq!(body["addOptions"]["searchForMovie"], true);
    }
}
