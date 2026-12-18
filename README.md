# BrewDash

BrewDash is a native app for LG webOS TVs that brings your home media server to the big screen. It shows a dashboard of what is downloading, airing and new, and gives each of your apps a full screen of its own, all driven by the TV remote.

It works with:

| Service | What BrewDash does with it |
| --- | --- |
| **SABnzbd** | Download queue, history, statistics, speed limits, news servers |
| **Radarr** | Movie library, details, searches, adding movies, queue, calendar, server details |
| **Sonarr** | Series, seasons and episodes, searches, adding series, queue, calendar, server details |
| **Seerr** (Overseerr, Jellyseerr) | Discovery, search, requests, approvals, issues |
| **NZBGet** | Download speed, free space, the queue and the history (read-only) |
| **qBittorrent** | Transfer speeds, torrents downloading and completed ones; pause, resume and remove torrents, switch the alternative speed limits |
| **Prowlarr** | Indexers with their state and usage, and health warnings (read-only) |
| **Tautulli** | Who is watching now, recent watch history and library sizes (read-only) |
| **Bazarr** | Missing subtitles, subtitle providers and health issues (read-only) |
| **Transmission** | Transfer speeds, torrents downloading and completed ones (read-only) |
| **Deluge** | Transfer speeds, torrents downloading and completed ones (read-only) |
| **Uptime Kuma** | The state of every monitor, worst first, with response times and certificate expiry (read-only) |
| **dashdot** | Live processor, memory, storage and network readings for a server (read-only) |
| **AdGuard Home** | Today's DNS numbers, a 24 hour chart, top lists, and pausing or turning protection back on |
| **MySpeed** | Internet speed test history and averages; run a test now, pause or resume the schedule |
| **Pi-hole** (v5 and v6) | Today's numbers, the last 24 hours, top lists, pausing blocking |
| **TMDB, Trakt, TVmaze, AniList** | Optional "what's new" rows on the dashboard |

Everything talks to your own servers over your home network. Only the optional online lists reach the internet.

![The BrewDash dashboard](docs/screenshots/dashboard.png)

> BrewDash runs on rooted LG TVs (webOS 4 or later) with the [Homebrew Channel](https://github.com/webosbrew/webos-homebrew-channel). It is not available in the LG Content Store.

**[Try the browser demo](https://sodasoba1.github.io/BrewDash/demo/)**: the real app on invented data, no TV needed.

## Documentation

The full guide, with screenshots of every screen, is at **<https://sodasoba1.github.io/BrewDash/>**:

- [Installation](https://sodasoba1.github.io/BrewDash/getting-started/) and [connecting your services](https://sodasoba1.github.io/BrewDash/services/) (a setup guide for each app, reverse proxies)
- [Dashboard](https://sodasoba1.github.io/BrewDash/dashboard/) and [screens and remote keys](https://sodasoba1.github.io/BrewDash/screens/)
- [Phone and QR setup](https://sodasoba1.github.io/BrewDash/phone-setup/) and [online lists](https://sodasoba1.github.io/BrewDash/online-lists/)
- [Troubleshooting](https://sodasoba1.github.io/BrewDash/troubleshooting/), [FAQ](https://sodasoba1.github.io/BrewDash/faq/) and [privacy and security](https://sodasoba1.github.io/BrewDash/privacy/)
- [Building from source](https://sodasoba1.github.io/BrewDash/building/)

## Quick start

1. Download `app.brewdash.soda_<version>_arm.ipk` from [Releases](https://github.com/sodasoba1/BrewDash/releases).
2. Install it with the Homebrew Channel, webOS Dev Manager or SSH ([how](https://sodasoba1.github.io/BrewDash/getting-started/)).
3. Open BrewDash. It starts in **Settings**: fill in each service on the TV, or choose **Set up with your phone** and scan the QR code.

## Building

Rust, SDL2 and OpenGL ES 2. `cargo run` starts a desktop preview; `node tools/mock-server.mjs` provides invented data for every screen. The TV package, browser demo and checks are described in [Building from source](https://sodasoba1.github.io/BrewDash/building/).

## Contributing

Issues and pull requests are welcome. Use [Conventional Commits](https://www.conventionalcommits.org/), run the checks in [Building from source](https://sodasoba1.github.io/BrewDash/building/#checks) and include screenshots for screen changes. Never put real addresses, keys or other personal details in code, tests or issues (use addresses like `192.168.1.20`). Third-party material needs a compatible licence and an entry in `NOTICE`; after changing dependencies, fonts, icons or bundled libraries, run `node tools/third-party-licenses.mjs`.

## Credits

<img src="assets/tmdb-logo.svg" alt="TMDB" height="20">

This product uses the TMDB API but is not endorsed or certified by TMDB. The TMDB logo is TMDB's official logo, used unchanged for this attribution.

- [TMDB](https://www.themoviedb.org): trending, popular and upcoming rows and age ratings.
- [TVmaze](https://www.tvmaze.com): tonight's TV schedule, licensed [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
- [AniList](https://anilist.co): trending and this season's anime.
- [Trakt](https://trakt.tv): the most anticipated movies and series.

The app shows the same credits, with the TMDB logo, under **Settings** → **About BrewDash**.

## License

BrewDash is licensed under the [Apache License 2.0](LICENSE).

You may use, change and share it, including in your own projects, as long as you keep the [NOTICE](NOTICE) file and credit the BrewDash project. See `NOTICE` for the third-party parts:

- Build scripts and webOS integration adapted from [Luma](https://github.com/ecklf/lg-luma) (MIT).
- [Inter](https://rsms.me/inter/) font (SIL Open Font License 1.1).
- [Ionicons](https://ionic.io/ionicons) (MIT).
- The [SDL](https://www.libsdl.org) library in the TV package (zlib license).
- The TMDB logo, which is TMDB's trademark and not covered by this license.

[`licenses/THIRD-PARTY-LICENSES.txt`](licenses/THIRD-PARTY-LICENSES.txt) has the full licence text of everything in the TV package, including every Rust crate. The app shows the same list under **Settings** → **About BrewDash** → **Open-source licences**.

BrewDash is not affiliated with SABnzbd, NZBGet, qBittorrent, Transmission, Deluge, Radarr, Sonarr, Prowlarr, Bazarr, Seerr, Tautulli, Uptime Kuma, dashdot, MySpeed, AdGuard Home, Pi-hole, TMDB, Trakt, TVmaze, AniList or LG. All names and trademarks belong to their owners and are used only to say which apps BrewDash connects to.
