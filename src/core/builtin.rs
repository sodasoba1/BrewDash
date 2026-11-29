//! TMDB token built in at compile time (see `build.rs`). Empty unless `BREWDASH_TMDB_TOKEN`
//! was set for the build.
include!(concat!(env!("OUT_DIR"), "/tmdb_builtin.rs"));

/// The built-in TMDB token, if this build has one.
pub fn tmdb_token() -> Option<String> {
    if MASKED.is_empty() {
        return None;
    }
    let bytes: Vec<u8> = MASKED.iter().zip(PAD).map(|(m, p)| m ^ p).collect();
    String::from_utf8(bytes).ok().filter(|s| !s.is_empty())
}
