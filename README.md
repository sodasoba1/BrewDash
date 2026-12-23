# BrewDash

BrewDash is a native app for LG webOS TVs that brings your home media server to the big screen. It shows a dashboard of what is downloading, airing and new, and gives each of your apps a full screen of its own, all driven by the TV remote.

It works with:

| Service | What BrewDash does with it |
| --- | --- |
| **SABnzbd** | Download queue, history, statistics, speed limits, news servers; change a category, retry or clear failed downloads |
| **Radarr** | Movie library, details, searches, adding movies, quality profiles, queue, calendar, server details |
| **Sonarr** | Series, seasons and episodes, searches, adding series, quality profiles, queue, calendar, server details |
| **Seerr** (Overseerr, Jellyseerr) | Discovery, search, requests, approvals, issues; Rotten Tomatoes and IMDb scores on a title's page |
| **NZBGet** | Download speed, free space, the queue and the history; pause, move or delete a download, download again, set a speed limit |
| **qBittorrent** | Transfer speeds, torrents downloading and completed ones; pause, resume, remove, queue order, recheck, categories, speed limits |
| **Prowlarr** | Indexers with their state and usage, and health warnings; test one or all, enable or disable one, send them to your apps |
| **Tautulli** | Who is watching now, recent watch history and library sizes; stop a stream (needs Plex Pass), refresh the libraries |
| **Bazarr** | Missing subtitles, subtitle providers and health issues; search for one title, run a task, let paused providers try again |
| **Transmission** | Transfer speeds, torrents downloading and completed ones; start, stop, remove, queue order, verify, alternative speed limits |
| **Deluge** | Transfer speeds, torrents downloading and completed ones; pause, resume, remove, queue order, recheck, speed limit |
| **Uptime Kuma** | The state of every monitor, worst first, with response times and certificate expiry (read-only) |
| **dashdot** | Live processor, memory, storage and network readings for a server (read-only) |
| **Blocky** | Blocking status, the last day's numbers and top lists; enable blocking, pause it for a while, refresh the block lists and flush the cache |
| **Prometheus** | Scrape targets up and down, firing alerts, and reloading the configuration when Prometheus allows it |
| **Grafana** | Version, database state, dashboards and data sources (read-only, service account token) |
| **Numa** | Queries, blocked and cached answers; blocking on or off, pause and resume, clear the cache |
| **Technitium DNS Server** | The last day's DNS numbers, a 24 hour chart, top lists; pause or switch blocking, update the block lists, clear the cache |
| **AdGuard Home** | Today's DNS numbers, a 24 hour chart, top lists; pause protection, switch safe browsing and parental control, update the lists, clear the cache |
| **MySpeed** | Internet speed test history and averages; run a test now, pause or resume the schedule |
| **Pi-hole** (v5 and v6) | Today's numbers, the last 24 hours, top lists, pausing blocking; on v6 also update the block lists and restart the DNS server |
| **TMDB, Trakt, TVmaze, AniList** | Optional "what's new" rows on the dashboard |

**Using the remote:** OK on a row opens what you can do with it, and holding OK (or the Menu key) opens the options of the whole app. The Magic Remote can point at any row. The menu on the left lists the apps you have set up and scrolls when there are more than fit; hold OK on an entry to refresh it, open its web page, test the connection or change its settings.

**Appearance** (Settings > Appearance): four themes (Midnight, OLED black, High contrast, Warm), an accent colour, text size (small, normal, large), animations (on or off), a refresh rate (fast, normal, relaxed), and a screen dimmer that fades the picture after 5 to 60 idle minutes to spare OLED panels. Changes apply to every screen at once, and to the phone pages.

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
3. Open BrewDash. It starts in **Settings**: fill in each service on the TV, or choose **Set up with your phone** and scan the QR code. **Phone** on the on-screen keyboard opens a page for just the app you are setting up; in a search box it opens a page to type on.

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

BrewDash is not affiliated with SABnzbd, NZBGet, qBittorrent, Transmission, Deluge, Radarr, Sonarr, Prowlarr, Bazarr, Seerr, Tautulli, Uptime Kuma, dashdot, MySpeed, AdGuard Home, Technitium DNS Server, Blocky, Prometheus, Grafana, Numa, Pi-hole, TMDB, Trakt, TVmaze, AniList or LG. All names and trademarks belong to their owners and are used only to say which apps BrewDash connects to.
