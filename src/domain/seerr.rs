//! Seerr (Overseerr/Jellyseerr API, `/api/v1`): discovery, search, requests and issues.
use super::api::{ApiResult, get_json, i, list, query_escape, s, send_json};
use crate::core::{
    config::ServiceConfig,
    http::{KeyAuth, Method, Transport},
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

const NAME: &str = "Seerr";

fn get(t: &dyn Transport, c: &ServiceConfig, path: &str) -> ApiResult<Value> {
    get_json(t, c, &format!("/api/v1{path}"), KeyAuth::Header, NAME)
}

fn send(
    t: &dyn Transport,
    c: &ServiceConfig,
    method: Method,
    path: &str,
    body: Option<&Value>,
) -> ApiResult<Value> {
    send_json(
        t,
        c,
        method,
        &format!("/api/v1{path}"),
        KeyAuth::Header,
        body,
        NAME,
    )
}

/// TMDB poster URL for a `posterPath` such as `/abc.jpg`.
pub fn poster_url(path: &str) -> Option<String> {
    (path.starts_with('/') && path.len() > 1 && !path.contains(".."))
        .then(|| format!("https://image.tmdb.org/t/p/w300{path}"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaType {
    Movie,
    Tv,
}

impl MediaType {
    pub fn key(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Tv => "tv",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "movie" => Some(Self::Movie),
            "tv" => Some(Self::Tv),
            _ => None,
        }
    }
}

/// Availability as Seerr reports it (`mediaInfo.status`).
pub fn availability_label(status: i64) -> &'static str {
    match status {
        2 => "Requested",
        3 => "Processing",
        4 => "Partly available",
        5 => "Available",
        6 => "Blocklisted",
        7 => "Deleted",
        _ => "",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Media {
    pub tmdb_id: i64,
    pub kind: MediaType,
    pub title: String,
    pub year: String,
    pub overview: String,
    pub poster: Option<String>,
    pub status: i64,
    pub rating: f64,
    /// Age rating in the chosen country, when it has been looked up (empty otherwise).
    pub certification: String,
}

fn parse_media(v: &Value, kind: Option<MediaType>) -> Option<Media> {
    let kind = kind.or_else(|| MediaType::parse(&s(v, "mediaType")))?;
    let title = match kind {
        MediaType::Movie => s(v, "title"),
        MediaType::Tv => s(v, "name"),
    };
    let date = match kind {
        MediaType::Movie => s(v, "releaseDate"),
        MediaType::Tv => s(v, "firstAirDate"),
    };
    Some(Media {
        tmdb_id: i(v, "id"),
        kind,
        title,
        year: date.chars().take(4).collect(),
        overview: s(v, "overview"),
        poster: poster_url(&s(v, "posterPath")),
        status: v
            .pointer("/mediaInfo/status")
            .and_then(Value::as_i64)
            .unwrap_or(0),
        rating: v.get("voteAverage").and_then(Value::as_f64).unwrap_or(0.),
        certification: String::new(),
    })
}

fn results(json: &Value, kind: Option<MediaType>) -> Vec<Media> {
    list(json.get("results").unwrap_or(&Value::Null))
        .iter()
        .filter_map(|v| parse_media(v, kind))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Trending,
    PopularMovies,
    UpcomingMovies,
    PopularTv,
    UpcomingTv,
}

impl Row {
    pub const ALL: [Self; 5] = [
        Self::Trending,
        Self::PopularMovies,
        Self::PopularTv,
        Self::UpcomingMovies,
        Self::UpcomingTv,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Trending => "Trending",
            Self::PopularMovies => "Popular movies",
            Self::UpcomingMovies => "Upcoming movies",
            Self::PopularTv => "Popular series",
            Self::UpcomingTv => "Upcoming series",
        }
    }

    fn path(self) -> (&'static str, Option<MediaType>) {
        match self {
            Self::Trending => ("/discover/trending", None),
            Self::PopularMovies => ("/discover/movies", Some(MediaType::Movie)),
            Self::UpcomingMovies => ("/discover/movies/upcoming", Some(MediaType::Movie)),
            Self::PopularTv => ("/discover/tv", Some(MediaType::Tv)),
            Self::UpcomingTv => ("/discover/tv/upcoming", Some(MediaType::Tv)),
        }
    }
}

pub fn discover(t: &dyn Transport, c: &ServiceConfig, row: Row) -> ApiResult<Vec<Media>> {
    let (path, kind) = row.path();
    let json = get(t, c, &format!("{path}?page=1"))?;
    Ok(results(&json, kind))
}

pub fn search(t: &dyn Transport, c: &ServiceConfig, query: &str) -> ApiResult<Vec<Media>> {
    let json = get(
        t,
        c,
        &format!("/search?query={}&page=1", query_escape(query)),
    )?;
    Ok(results(&json, None))
}

#[derive(Clone, Debug, PartialEq)]
pub struct SeasonInfo {
    pub number: i64,
    pub name: String,
    pub episodes: i64,
    /// Availability or request status for this season (0 when nothing is known).
    pub status: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Details {
    pub media: Media,
    pub seasons: Vec<SeasonInfo>,
    pub genres: Vec<String>,
    pub runtime: i64,
    pub tagline: String,
    /// Age ratings by country (TMDB's, passed through by Seerr).
    pub certifications: Vec<(String, String)>,
    /// Series only: the TVDB id Sonarr needs (0 when unknown).
    pub tvdb_id: i64,
}

pub fn details(
    t: &dyn Transport,
    c: &ServiceConfig,
    kind: MediaType,
    tmdb_id: i64,
) -> ApiResult<Details> {
    let json = get(t, c, &format!("/{}/{tmdb_id}", kind.key()))?;
    let media = parse_media(&json, Some(kind)).ok_or("Seerr sent an unknown item")?;
    let season_status = |n: i64| {
        list(json.pointer("/mediaInfo/seasons").unwrap_or(&Value::Null))
            .iter()
            .find(|s| i(s, "seasonNumber") == n)
            .map_or(0, |s| i(s, "status"))
    };
    Ok(Details {
        seasons: list(json.get("seasons").unwrap_or(&Value::Null))
            .iter()
            .map(|season| SeasonInfo {
                number: i(season, "seasonNumber"),
                name: s(season, "name"),
                episodes: i(season, "episodeCount"),
                status: season_status(i(season, "seasonNumber")),
            })
            .filter(|season| season.number > 0)
            .collect(),
        genres: list(json.get("genres").unwrap_or(&Value::Null))
            .iter()
            .map(|g| s(g, "name"))
            .collect(),
        runtime: i(&json, "runtime"),
        tagline: s(&json, "tagline"),
        tvdb_id: json
            .pointer("/externalIds/tvdbId")
            .and_then(Value::as_i64)
            .unwrap_or(0),
        certifications: super::discover::certifications(
            json.pointer("/releases/results")
                .or_else(|| json.pointer("/contentRatings/results"))
                .unwrap_or(&Value::Null),
        ),
        media,
    })
}

/// Review scores Seerr passes through from Rotten Tomatoes and IMDb. Each is absent when unknown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ratings {
    /// Tomatometer, 0-100.
    pub critics: Option<i64>,
    /// Popcornmeter, 0-100.
    pub audience: Option<i64>,
    /// IMDb, 0-10 (movies only: Seerr has no IMDb score for series).
    pub imdb: Option<f64>,
}

impl Ratings {
    pub fn is_empty(&self) -> bool {
        self.critics.is_none() && self.audience.is_none() && self.imdb.is_none()
    }
}

/// Reads both shapes: movies nest `rt` and `imdb`, series send the Rotten Tomatoes fields flat.
fn parse_ratings(json: &Value) -> Ratings {
    let rt = json.get("rt").unwrap_or(json);
    let percent = |key: &str| {
        rt.get(key)
            .and_then(Value::as_f64)
            .map(|n| n.clamp(0., 100.).round() as i64)
    };
    Ratings {
        critics: percent("criticsScore"),
        audience: percent("audienceScore"),
        imdb: json
            .pointer("/imdb/criticsScore")
            .and_then(Value::as_f64)
            .filter(|n| *n > 0.),
    }
}

const RATINGS_TTL: Duration = Duration::from_secs(12 * 3600);
const RATINGS_CAP: usize = 512;

type RatingsCache = HashMap<(&'static str, i64), (Instant, Ratings)>;

/// Scores change slowly, so they are kept for the session: each title is asked for once per
/// 12 hours however often its page is opened. Nothing is written to disk.
static RATINGS: LazyLock<Mutex<RatingsCache>> = LazyLock::new(Mutex::default);

/// Fetched on a title's page only (never per poster). Movies use `ratingscombined`, falling back
/// to `ratings` (Rotten Tomatoes only) on Seerr versions that lack it; series use `ratings`.
pub fn ratings(
    t: &dyn Transport,
    c: &ServiceConfig,
    kind: MediaType,
    tmdb_id: i64,
) -> ApiResult<Ratings> {
    let key = (kind.key(), tmdb_id);
    if let Ok(cache) = RATINGS.lock()
        && let Some((at, hit)) = cache.get(&key)
        && at.elapsed() < RATINGS_TTL
    {
        return Ok(hit.clone());
    }
    let json = match kind {
        MediaType::Movie => get(t, c, &format!("/movie/{tmdb_id}/ratingscombined"))
            .or_else(|_| get(t, c, &format!("/movie/{tmdb_id}/ratings")))?,
        MediaType::Tv => get(t, c, &format!("/tv/{tmdb_id}/ratings"))?,
    };
    let found = parse_ratings(&json);
    if let Ok(mut cache) = RATINGS.lock() {
        if cache.len() >= RATINGS_CAP {
            cache.clear();
        }
        cache.insert(key, (Instant::now(), found.clone()));
    }
    Ok(found)
}

/// `seasons` is ignored for movies; an empty list requests every season of a series.
pub fn request(
    t: &dyn Transport,
    c: &ServiceConfig,
    kind: MediaType,
    tmdb_id: i64,
    seasons: &[i64],
) -> ApiResult<()> {
    let mut body = json!({ "mediaType": kind.key(), "mediaId": tmdb_id });
    if kind == MediaType::Tv {
        body["seasons"] = if seasons.is_empty() {
            json!("all")
        } else {
            json!(seasons)
        };
    }
    send(t, c, Method::Post, "/request", Some(&body)).map(|_| ())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Pending,
    All,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub id: i64,
    /// 1 pending approval, 2 approved, 3 declined, 4 failed, 5 completed.
    pub status: i64,
    pub kind: MediaType,
    pub tmdb_id: i64,
    pub media_status: i64,
    pub requested_by: String,
    pub created: String,
    pub seasons: Vec<i64>,
    /// Filled from the details endpoint (the request list has no titles).
    pub title: String,
    pub poster: Option<String>,
}

impl Request {
    pub fn status_label(&self) -> &'static str {
        match self.status {
            1 => "Pending approval",
            2 => "Approved",
            3 => "Declined",
            4 => "Failed",
            5 => "Completed",
            _ => "Unknown",
        }
    }
}

/// Requests, newest first, with titles and posters filled in.
pub fn requests(t: &dyn Transport, c: &ServiceConfig, filter: Filter) -> ApiResult<Vec<Request>> {
    let filter = match filter {
        Filter::Pending => "pending",
        Filter::All => "all",
    };
    let json = get(
        t,
        c,
        &format!("/request?take=40&skip=0&filter={filter}&sort=added"),
    )?;
    let mut out: Vec<Request> = list(json.get("results").unwrap_or(&Value::Null))
        .iter()
        .filter_map(|r| {
            let media = r.get("media")?;
            Some(Request {
                id: i(r, "id"),
                status: i(r, "status"),
                kind: MediaType::parse(&s(r, "type"))
                    .or_else(|| MediaType::parse(&s(media, "mediaType")))?,
                tmdb_id: i(media, "tmdbId"),
                media_status: i(media, "status"),
                requested_by: r
                    .pointer("/requestedBy/displayName")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                created: s(r, "createdAt"),
                seasons: list(r.get("seasons").unwrap_or(&Value::Null))
                    .iter()
                    .map(|s| i(s, "seasonNumber"))
                    .collect(),
                title: String::new(),
                poster: None,
            })
        })
        .collect();
    for request in &mut out {
        if let Ok(d) = details(t, c, request.kind, request.tmdb_id) {
            request.title = d.media.title;
            request.poster = d.media.poster;
        } else {
            request.title = format!("TMDB {}", request.tmdb_id);
        }
    }
    Ok(out)
}

pub fn approve(t: &dyn Transport, c: &ServiceConfig, id: i64) -> ApiResult<()> {
    send(t, c, Method::Post, &format!("/request/{id}/approve"), None).map(|_| ())
}

pub fn decline(t: &dyn Transport, c: &ServiceConfig, id: i64) -> ApiResult<()> {
    send(t, c, Method::Post, &format!("/request/{id}/decline"), None).map(|_| ())
}

/// Sends a failed request to Radarr or Sonarr again.
pub fn retry(t: &dyn Transport, c: &ServiceConfig, id: i64) -> ApiResult<()> {
    send(t, c, Method::Post, &format!("/request/{id}/retry"), None).map(|_| ())
}

pub fn delete_request(t: &dyn Transport, c: &ServiceConfig, id: i64) -> ApiResult<()> {
    send(t, c, Method::Delete, &format!("/request/{id}"), None).map(|_| ())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Counts {
    pub pending: i64,
    pub approved: i64,
    pub processing: i64,
    pub available: i64,
    pub total: i64,
}

pub fn counts(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Counts> {
    let json = get(t, c, "/request/count")?;
    Ok(Counts {
        pending: i(&json, "pending"),
        approved: i(&json, "approved"),
        processing: i(&json, "processing"),
        available: i(&json, "available"),
        total: i(&json, "total"),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub id: i64,
    pub kind: String,
    pub open: bool,
    pub title: String,
    pub poster: Option<String>,
    pub reporter: String,
    pub message: String,
    pub created: String,
}

pub fn issues(t: &dyn Transport, c: &ServiceConfig) -> ApiResult<Vec<Issue>> {
    let json = get(t, c, "/issue?take=30&skip=0&sort=added&filter=open")?;
    let mut out = Vec::new();
    for v in list(json.get("results").unwrap_or(&Value::Null)) {
        let media = v.get("media").unwrap_or(&Value::Null);
        let kind = MediaType::parse(&s(media, "mediaType")).unwrap_or(MediaType::Movie);
        let tmdb = i(media, "tmdbId");
        let (title, poster) = match details(t, c, kind, tmdb) {
            Ok(d) => (d.media.title, d.media.poster),
            Err(_) => (format!("TMDB {tmdb}"), None),
        };
        out.push(Issue {
            id: i(v, "id"),
            kind: match i(v, "issueType") {
                1 => "Video",
                2 => "Audio",
                3 => "Subtitles",
                _ => "Other",
            }
            .into(),
            open: i(v, "status") == 1,
            title,
            poster,
            reporter: v
                .pointer("/createdBy/displayName")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            message: list(v.get("comments").unwrap_or(&Value::Null))
                .first()
                .map(|c| s(c, "message"))
                .unwrap_or_default(),
            created: s(v, "createdAt"),
        });
    }
    Ok(out)
}

pub fn comment_issue(
    t: &dyn Transport,
    c: &ServiceConfig,
    id: i64,
    message: &str,
) -> ApiResult<()> {
    let body = json!({ "message": message });
    send(
        t,
        c,
        Method::Post,
        &format!("/issue/{id}/comment"),
        Some(&body),
    )
    .map(|_| ())
}

pub fn resolve_issue(t: &dyn Transport, c: &ServiceConfig, id: i64) -> ApiResult<()> {
    send(t, c, Method::Post, &format!("/issue/{id}/resolved"), None).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api::fake::{Fake, config};

    #[test]
    fn requests_get_titles_from_details() {
        let fake = Fake::new()
            .on(
                Method::Get,
                "/api/v1/request?",
                200,
                r#"{"results":[{"id":5,"status":1,"type":"tv","createdAt":"2026-11-01T00:00:00Z",
                "requestedBy":{"displayName":"Sam"},"seasons":[{"seasonNumber":2}],
                "media":{"tmdbId":77,"mediaType":"tv","status":2}}]}"#,
            )
            .on(
                Method::Get,
                "/api/v1/tv/77",
                200,
                r#"{"id":77,"name":"A Show","firstAirDate":"2020-01-01","posterPath":"/p.jpg",
                "seasons":[{"seasonNumber":0},{"seasonNumber":1,"episodeCount":8}]}"#,
            );
        let list = requests(&fake, &config(), Filter::Pending).unwrap();
        assert_eq!(list[0].title, "A Show");
        assert_eq!(
            list[0].poster.as_deref(),
            Some("https://image.tmdb.org/t/p/w300/p.jpg")
        );
        assert_eq!(list[0].seasons, [2]);
        assert_eq!(list[0].status_label(), "Pending approval");
        let d = details(&fake, &config(), MediaType::Tv, 77).unwrap();
        assert_eq!(d.seasons.len(), 1, "specials are not requestable");
    }

    #[test]
    fn tv_requests_send_seasons_or_all() {
        let fake = Fake::new().on(Method::Post, "/api/v1/request", 201, "{}");
        request(&fake, &config(), MediaType::Tv, 1, &[]).unwrap();
        let body = fake
            .called(Method::Post, "/api/v1/request")
            .unwrap()
            .unwrap();
        assert_eq!(body["seasons"], "all");
        request(&fake, &config(), MediaType::Movie, 2, &[1]).unwrap();
    }

    #[test]
    fn movie_ratings_read_rt_and_imdb_and_are_cached() {
        let fake = Fake::new().on(
            Method::Get,
            "/api/v1/movie/9101/ratingscombined",
            200,
            r#"{"rt":{"title":"A","criticsScore":85,"criticsRating":"Fresh","audienceScore":65,"audienceRating":"Upright"},
            "imdb":{"title":"A","criticsScore":6.5}}"#,
        );
        let r = ratings(&fake, &config(), MediaType::Movie, 9101).unwrap();
        assert_eq!(
            (r.critics, r.audience, r.imdb),
            (Some(85), Some(65), Some(6.5))
        );
        // A second look must not reach the server.
        let again = ratings(&fake, &config(), MediaType::Movie, 9101).unwrap();
        assert_eq!(again, r);
        assert_eq!(fake.count(Method::Get, "/api/v1/movie/9101"), 1);
    }

    #[test]
    fn older_servers_fall_back_to_rt_only_and_series_use_flat_scores() {
        let fake = Fake::new()
            .on(Method::Get, "/api/v1/movie/9102/ratingscombined", 404, "{}")
            .on(
                Method::Get,
                "/api/v1/movie/9102/ratings",
                200,
                r#"{"criticsScore":40}"#,
            )
            .on(
                Method::Get,
                "/api/v1/tv/9103/ratings",
                200,
                r#"{"title":"S","criticsScore":91,"audienceScore":88}"#,
            );
        let movie = ratings(&fake, &config(), MediaType::Movie, 9102).unwrap();
        assert_eq!(
            (movie.critics, movie.audience, movie.imdb),
            (Some(40), None, None)
        );
        let tv = ratings(&fake, &config(), MediaType::Tv, 9103).unwrap();
        assert_eq!(
            (tv.critics, tv.audience, tv.imdb),
            (Some(91), Some(88), None)
        );
        assert!(Ratings::default().is_empty());
    }

    #[test]
    fn ratings_errors_are_not_cached() {
        let fake = Fake::new();
        assert!(ratings(&fake, &config(), MediaType::Tv, 9104).is_err());
        let fake = Fake::new().on(
            Method::Get,
            "/api/v1/tv/9104/ratings",
            200,
            r#"{"criticsScore":70}"#,
        );
        assert_eq!(
            ratings(&fake, &config(), MediaType::Tv, 9104)
                .unwrap()
                .critics,
            Some(70)
        );
    }

    #[test]
    fn poster_paths_cannot_escape_tmdb() {
        assert_eq!(poster_url(""), None);
        assert_eq!(poster_url("/../x"), None);
        assert!(poster_url("/a.jpg").is_some());
    }
}
