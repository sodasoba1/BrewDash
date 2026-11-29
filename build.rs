//! Bakes an optional TMDB read access token into the binary.
//!
//! Set `BREWDASH_TMDB_TOKEN` when building a release. The token is XOR-masked with a fresh
//! random pad each build so it does not appear as plain text in the binary. This only hides it
//! from casual inspection; anyone with the .ipk can still recover it. A key entered in Settings
//! always takes priority. Without the variable, no token is built in.
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::{env, fs, path::Path};

fn pad(len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len + 8);
    let mut n = 0u64;
    while out.len() < len {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(n);
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos()),
        );
        out.extend_from_slice(&h.finish().to_le_bytes());
        n += 1;
    }
    out.truncate(len);
    out
}

fn main() {
    println!("cargo:rerun-if-env-changed=BREWDASH_TMDB_TOKEN");
    println!("cargo:rerun-if-changed=build.rs");
    let token = env::var("BREWDASH_TMDB_TOKEN").unwrap_or_default();
    let token = token.trim().as_bytes();
    let pad = pad(token.len());
    let masked: Vec<u8> = token.iter().zip(&pad).map(|(t, p)| t ^ p).collect();
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("tmdb_builtin.rs");
    fs::write(
        out,
        format!("const PAD: &[u8] = &{pad:?};\nconst MASKED: &[u8] = &{masked:?};\n"),
    )
    .expect("write tmdb_builtin.rs");
}
