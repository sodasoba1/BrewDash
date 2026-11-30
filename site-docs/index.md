# BrewDash

**Your media server, on the big screen.**

BrewDash is a native, remote-controlled dashboard for rooted LG webOS TVs. It brings your media libraries, download queue, requests, release calendar and network monitoring together in one place.

[Try it in your browser](try-demo.md): the real app on invented data, no TV needed.

![BrewDash dashboard](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashboard.png)

## What it does

| Integration | What you can do |
|---|---|
| **SABnzbd** | Monitor the queue, history and statistics; pause, resume, reorder and manage downloads. |
| **Radarr** | Browse movies, inspect details, search releases, manage the queue and review missing titles and health. |
| **Sonarr** | Browse series, seasons and episodes; search, monitor and review queue, calendar and health. |
| **Seerr** | Discover titles, submit and manage requests, approve or decline requests, and handle issues. Overseerr and Jellyseerr are also supported. |
| **Pi-hole v5/v6** | View query and block statistics, charts, top lists and control blocking. |
| **Online sources** | Add discovery rows from TMDB, Trakt, TVmaze and AniList. |

BrewDash connects directly to the service addresses you configure. It is designed for your home network, not as a cloud account or remote-access service.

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
