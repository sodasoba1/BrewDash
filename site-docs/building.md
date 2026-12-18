# Building from source

BrewDash is written in Rust with SDL2 and OpenGL ES 2.

## Desktop preview

On Linux (or WSL on Windows) with Rust and SDL2 development files (`libsdl2-dev`):

```sh
cargo run
```

To try every screen without servers, start the mock servers and point BrewDash at the settings file they write:

```sh
node tools/mock-server.mjs
BREWDASH_SETTINGS=/tmp/brewdash-mock-settings.json cargo run
```

Keyboard: arrows, Enter (hold for options), Escape for Back, Tab or F1 for options. The mouse works like the Magic Remote pointer.

## Browser demo

The same app compiled to WebAssembly, for trying BrewDash without a TV. It runs on the invented data in `tools/mock-data.mjs` (the same data as the mock servers and the screenshots in this guide) and never makes a network request. Phone setup and opening local sites only show a note there.

Needs [Emscripten](https://emscripten.org/docs/getting_started/downloads.html) (`emcc` on the path):

```sh
rustup target add wasm32-unknown-emscripten
sh tools/build-demo.sh       # static site in dist/demo/
cd dist/demo && python3 -m http.server 8000
```

The published demo is at <https://sodasoba1.github.io/BrewDash/demo/>. To update it, commit the contents of `dist/demo/` to the public repository's `demo` branch; that republishes the site. The output is plain static files, so any static host works.

## TV package

The webOS toolchain runs on Linux (including WSL) and macOS.

```sh
npm install                  # webOS CLI tools for packaging
node tools/setup-webos-sdk.mjs
sh tools/build-webos.sh      # ARM build
node tools/package.mjs       # .ipk in dist/
BREWDASH_TV_SSH=<ssh-host> sh tools/install-tv.sh
```

Optional built-in TMDB key: set `BREWDASH_TMDB_TOKEN` to a TMDB read access token before `tools/build-webos.sh`. The token is XOR-masked into the binary, which hides it from casual inspection but not from someone who unpacks the .ipk, so only build it into packages you keep to yourself. A key entered in Settings always takes priority.

`WEBOS_NDK`, `CARGO_TARGET_DIR` and `ARES_PACKAGE` can point at existing copies of the toolchain, build folder and packager.

## Checks

```sh
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --features webos -- -D warnings
node tools/third-party-licenses.mjs --check   # the licence list matches Cargo.lock
sh tools/screenshots.sh target/debug/brewdash /tmp/brewdash-shots
sh tools/readme-shots.sh /tmp/brewdash-shots   # refresh the docs screenshots
```

Tests never contact real servers: every network call goes through one interface that tests replace with canned answers.

## Project layout

```
src/
  main.rs         window, OpenGL ES context and event loop
  core/           settings and the HTTP client
  domain/         one module per service API, with tests
  graphics/       batched OpenGL ES renderer and text
  ui/             sections, screens, menus, keyboard, background jobs, posters
  adapters/       settings storage, phone page server, browser launch
assets/           fonts, icons, the TMDB logo, the phone page
tools/            webOS build and packaging, TV install, mock servers, screenshots
docs/             API map, design decisions and the screenshots used by the docs site
```

## Contributing

Issues and pull requests are welcome.

- Use [Conventional Commits](https://www.conventionalcommits.org/) for commit messages.
- Run the checks above before opening a pull request, and include screenshots for screen changes.
- Never put real addresses, keys or other personal details in code, tests or issues. Tests use addresses like `192.168.1.20`.
- Third-party material needs a license that allows it, and an entry in `NOTICE`. After changing dependencies, fonts, icons or bundled libraries, run `node tools/third-party-licenses.mjs` to refresh `licenses/`.

## License

BrewDash is licensed under the [Apache License 2.0](https://github.com/sodasoba1/BrewDash/blob/main/LICENSE).

You may use, change and share it, including in your own projects, as long as you keep the [NOTICE](https://github.com/sodasoba1/BrewDash/blob/main/NOTICE) file and credit the BrewDash project. See `NOTICE` for the third-party parts:

- Build scripts and webOS integration adapted from [Luma](https://github.com/ecklf/lg-luma) (MIT).
- [Inter](https://rsms.me/inter/) font (SIL Open Font License 1.1).
- [Ionicons](https://ionic.io/ionicons) (MIT).
- The [SDL](https://www.libsdl.org) library in the TV package (zlib license).
- The TMDB logo, which is TMDB's trademark and not covered by this license.

[`licenses/THIRD-PARTY-LICENSES.txt`](https://github.com/sodasoba1/BrewDash/blob/main/licenses/THIRD-PARTY-LICENSES.txt) has the full licence text of everything in the TV package, including every Rust crate. The app shows the same list under **Settings** → **About BrewDash** → **Open-source licences**.
