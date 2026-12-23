# BrewDash

**Your media server, on the big screen.**

BrewDash is a native, remote-controlled dashboard for rooted LG webOS TVs. It brings your media libraries, download queue, requests, release calendar and network monitoring together in one place.

[Try it in your browser](try-demo.md): the real app on invented data, no TV needed.

![BrewDash dashboard](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashboard.png)

## What it works with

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

Everything talks to your own servers over your home network. Only the optional online lists reach the internet.

## Features

- **Dashboard:** search and shortcuts, a card for every app you set up, what is airing next, recently downloaded, pending requests, movies coming soon, missing movies, and "what's new" rows: trending, popular and upcoming movies and series (from Seerr when it is set up), the most anticipated titles, tonight's TV schedule and anime. Titles you already have are left out. Cards can be moved, hidden, and set to full or half width.
- **Search:** one search across your Radarr and Sonarr libraries, plus new titles to add or request.
- **Calendar:** upcoming episodes and movie releases (cinema, digital, physical) in one list, by day.
- **SABnzbd:** pause and resume everything or single downloads, reorder, change priority or category, delete; retry one or all failed downloads, clear the history; pause for a set time; limit speed; add an NZB by address; turn news servers on and off.
- **Radarr:** library grid with filters, sorting and an A–Z quick jump, movie details with monitoring, quality profile, automatic and interactive searches, history and deletion, queue, calendar, missing movies, searching for upgrades, adding movies with your own quality profiles, and server details.
- **Sonarr:** the same for series (A–Z quick jump included), plus seasons and episodes with per-season and per-episode searches and monitoring.
- **Seerr:** discovery rows, search, Rotten Tomatoes and IMDb scores on a title's page, requests with a season picker, approving, declining, retrying and deleting requests, and replying to or resolving issues.
- **Pi-hole:** queries and blocks today, a 24-hour chart, top blocked domains and top clients, and pausing blocking for 5 minutes, 30 minutes or an hour. On v6 also updating the block lists and restarting the DNS server.
- **NZBGet:** speed, what is left, free disk space, the download queue with progress and the history. Pause, move or delete a download, download something again, and limit the speed. It has its own screen in the menu once you enable it under **Settings** → **More services**.
- **qBittorrent:** download and upload speed, the torrents still downloading (progress, speed, time left) and the completed ones (ratio, size). Pause, resume or remove a torrent, change its category and place in the queue, recheck it, limit the speed and switch the alternative speed limits. Same place: **Settings** → **More services**.
- **Prowlarr:** your indexers (Usenet and torrent) with whether each works, is blocked after failures or is switched off, how many searches and grabs each has had and its response time, plus Prowlarr's own health warnings. Test one or all, switch one on or off, and send the indexers to your apps. Same place: **Settings** → **More services**.
- **Tautulli:** who is watching right now (title, progress, direct play or transcode, player, bandwidth), the recent watch history and the size of each library. Stop a stream (needs Plex Pass) and refresh the libraries. Same place: **Settings** → **More services**.
- **Bazarr:** how many episodes and movies still miss a subtitle and in which languages, whether each subtitle provider works or is paused, and Bazarr's own health issues. Search for one title's subtitles, run a task, and let paused providers try again. Same place: **Settings** → **More services**.
- **Transmission:** download and upload speed, the torrents still downloading and the completed ones. Start, stop or remove a torrent, change its place in the queue, verify it and switch the alternative speed limits. Works with Transmission 3 and 4, including the newer JSON-RPC protocol of 4.1. Same place: **Settings** → **More services**.
- **Deluge:** download and upload speed, the torrents still downloading and the completed ones. Pause, resume or remove a torrent, change its place in the queue, recheck it and limit the speed. Works with Deluge 2 through its Web UI. Same place: **Settings** → **More services**.
- **Uptime Kuma:** every monitor with its state (down first), response time and certificate expiry, read-only. Needs an API key. Same place: **Settings** → **More services**.
- **dashdot:** live processor load and temperature, memory, every drive's use and network speed, with charts that fill in while the screen is open. Read-only. No login needed. Same place: **Settings** → **More services**.
- **MySpeed:** the latest result, a chart of recent speed tests, averages and the newest results, with buttons to run a test now and to pause or resume the schedule. No login needed unless you set a password in MySpeed. Same place: **Settings** → **More services**.
- **AdGuard Home:** today's queries, blocked share and response time, a chart of the last 24 hours, the top queried and blocked domains and the busiest devices. Pause protection for a while or turn it off and on, switch safe browsing and parental control, update the block lists and clear the cache. Needs your AdGuard Home username and password. Same place: **Settings** → **More services**.
- **Technitium DNS Server:** the last day's queries, blocked share and clients, a 24-hour chart and top lists. Pause blocking or switch it, update the block lists and clear the cache. Needs an API token. Same place: **Settings** → **More services**.
- **Blocky:** whether blocking is on, the last day's queries and top lists, and buttons to enable blocking, pause it, refresh the lists and flush the cache. Same place: **Settings** → **More services**.
- **Numa:** queries, blocked and cached answers, and buttons to switch blocking, pause it and clear the cache. Same place: **Settings** → **More services**.
- **Prometheus:** which scrape targets are up or down and which alerts are firing, and reloading the configuration when Prometheus allows it. Same place: **Settings** → **More services**.
- **Grafana:** its version and database state, your dashboards and your data sources, read-only. Same place: **Settings** → **More services**.
- **My sites:** your own pages on the local network (a router, a NAS, a custom dashboard), opened in the TV's browser. Off until you switch it on under **Settings** → **More services**.
- **Settings:** each service with its connection state (the extra apps you enable join the list), free space on Radarr's and Sonarr's root folders, the online list keys, the age-rating country, **More services** for the extra apps, and an About page with the data-source credits and every open-source licence.
- **Phone setup:** scan a QR code to type addresses, keys and search text on your phone instead of the remote. From an app's own settings, the phone page shows just that app.
- **Magic Remote:** point, click and scroll, as well as the arrow keys. Every row in every list can be pointed at.
- **Appearance:** four themes, accent colours, text size, animations on or off, refresh rate, and a screen dimmer for OLED panels. See [Appearance](screens.md#appearance).

## Requirements at a glance

- A rooted LG webOS TV with Homebrew Channel installed.
- webOS 4 or later.
- The TV must be able to reach the services you want to connect.
- An IPK installer such as **webOS Dev Manager** on your computer, Homebrew Channel, or SSH.

BrewDash is not distributed through the LG Content Store. See [Installation](getting-started.md) for the complete process, including webOS Dev Manager.

## Documentation

Every guide has its own page. Use the navigation bar at the top of the site, or open a guide directly:

- [Installation and first launch](getting-started.md) — download the IPK and install it with webOS Dev Manager, Homebrew Channel or SSH.
- [Connecting services](services.md) — addresses, ports, URL bases, API keys and supported integrations.
- [Dashboard and layout](dashboard.md) — cards, focus navigation, discovery rows and custom layout.
- [Screens and controls](screens.md) — the side menu, search, calendar and each service screen.
- [Phone and QR setup](phone-setup.md) — configure BrewDash from a phone on your LAN.
- [Online lists](online-lists.md) — TMDB, Trakt, TVmaze, AniList and age-rating settings.
- [Troubleshooting](troubleshooting.md) — connection errors, network checks, QR failures and service-specific issues.
- [FAQ](faq.md) — common setup and usage questions.
- [Privacy and security](privacy.md) — local connections, stored credentials and the temporary phone server.

## Screenshots

The screenshots throughout this guide are captured from BrewDash using the project's screenshot tooling and local mock services. They show the real interface with generated sample data; they are not screenshots of a user's live media server. The full set is stored in [docs/screenshots](https://github.com/sodasoba1/BrewDash/tree/main/docs/screenshots).

## Project links

- [Download the latest BrewDash IPK](https://github.com/sodasoba1/BrewDash/releases)
- [Source code](https://github.com/sodasoba1/BrewDash)
- [Report a bug or request a feature](https://github.com/sodasoba1/BrewDash/issues)
- [Build from source](building.md)

BrewDash is licensed under Apache 2.0. See [LICENSE](https://github.com/sodasoba1/BrewDash/blob/main/LICENSE) and [NOTICE](https://github.com/sodasoba1/BrewDash/blob/main/NOTICE).
