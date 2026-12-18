# BrewDash

**Your media server, on the big screen.**

BrewDash is a native, remote-controlled dashboard for rooted LG webOS TVs. It brings your media libraries, download queue, requests, release calendar and network monitoring together in one place.

[Try it in your browser](try-demo.md): the real app on invented data, no TV needed.

![BrewDash dashboard](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashboard.png)

## What it works with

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

## Features

- **Dashboard:** search and shortcuts, SABnzbd's two-week download chart, NZBGet's queue, Pi-hole, what is airing next, recently downloaded, pending requests, movies coming soon, missing movies, and "what's new" rows: trending, popular and upcoming movies and series (from Seerr when it is set up), the most anticipated titles, tonight's TV schedule and anime. Titles you already have are left out. Cards can be moved, hidden, and set to full or half width.
- **Search:** one search across your Radarr and Sonarr libraries, plus new titles to add or request.
- **Calendar:** upcoming episodes and movie releases (cinema, digital, physical) in one list, by day.
- **SABnzbd:** pause and resume everything or single downloads, reorder, change priority, delete; retry or delete history; pause for a set time; limit speed; add an NZB by address; turn news servers on and off.
- **Radarr:** library grid with filters, sorting and an A–Z quick jump, movie details with monitoring, automatic and interactive searches, history and deletion, queue, calendar, missing movies, adding movies with your own quality profiles, and server details.
- **Sonarr:** the same for series (A–Z quick jump included), plus seasons and episodes with per-season and per-episode searches and monitoring.
- **Seerr:** discovery rows, search, requests with a season picker, approving, declining and deleting requests, and replying to or resolving issues.
- **Pi-hole:** queries and blocks today, a 24-hour chart, top blocked domains and top clients, and pausing blocking for 5 minutes, 30 minutes or an hour.
- **NZBGet:** speed, what is left, free disk space, the download queue with progress and the history, read-only. It has its own screen in the menu once you enable it under **Settings** → **More services**.
- **qBittorrent:** download and upload speed, the torrents still downloading (progress, speed, time left) and the completed ones (ratio, size). **OK** on a torrent pauses, resumes or removes it; holding **OK** pauses or resumes everything and switches the alternative speed limits. Same place: **Settings** → **More services**.
- **Prowlarr:** your indexers (Usenet and torrent) with whether each works, is blocked after failures or is switched off, how many searches and grabs each has had and its response time, plus Prowlarr's own health warnings, read-only. Same place: **Settings** → **More services**.
- **Tautulli:** who is watching right now (title, progress, direct play or transcode, player, bandwidth), the recent watch history and the size of each library, read-only. Same place: **Settings** → **More services**.
- **Bazarr:** how many episodes and movies still miss a subtitle and in which languages, whether each subtitle provider works or is paused, and Bazarr's own health issues, read-only. Same place: **Settings** → **More services**.
- **Transmission:** download and upload speed, the torrents still downloading (progress, speed, time left) and the completed ones (ratio, size), read-only. Works with Transmission 3 and 4, including the newer JSON-RPC protocol of 4.1. Same place: **Settings** → **More services**.
- **Deluge:** download and upload speed, the torrents still downloading (progress, speed, time left) and the completed ones (ratio, size), read-only. Works with Deluge 2 through its Web UI. Same place: **Settings** → **More services**.
- **Uptime Kuma:** every monitor with its state (down first), response time and certificate expiry, read-only. Needs an API key. Same place: **Settings** → **More services**.
- **dashdot:** live processor load and temperature, memory, every drive's use and network speed, with charts that fill in while the screen is open. Read-only. No login needed. Same place: **Settings** → **More services**.
- **MySpeed:** the latest result, a chart of recent speed tests, averages and the newest results, with buttons to run a test now and to pause or resume the schedule. No login needed unless you set a password in MySpeed. Same place: **Settings** → **More services**.
- **AdGuard Home:** today's queries, blocked share and response time, a chart of the last 24 hours, the top queried and blocked domains and the busiest devices, with buttons to pause protection for a while or turn it off and on. Needs your AdGuard Home username and password. Same place: **Settings** → **More services**.
- **My sites:** your own pages on the local network (a router, a NAS, a custom dashboard), opened in the TV's browser. Off until you switch it on under **Settings** → **More services**.
- **Settings:** each service with its connection state (the extra apps you enable join the list), free space on Radarr's and Sonarr's root folders, the online list keys, the age-rating country, **More services** for the extra apps, and an About page with the data-source credits and every open-source licence.
- **Phone setup:** scan a QR code to type addresses, keys and search text on your phone instead of the remote.
- **Magic Remote:** point, click and scroll, as well as the arrow keys.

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
- [Build from source](https://github.com/sodasoba1/BrewDash#building-from-source)

BrewDash is licensed under Apache 2.0. See [LICENSE](https://github.com/sodasoba1/BrewDash/blob/main/LICENSE) and [NOTICE](https://github.com/sodasoba1/BrewDash/blob/main/NOTICE).
