# Frequently asked questions

## What is BrewDash?

BrewDash is a native webOS dashboard for rooted LG TVs. It provides a remote-friendly interface for more than twenty self-hosted apps, among them SABnzbd, Radarr, Sonarr, Seerr (including Overseerr and Jellyseerr), torrent clients, ad blockers and monitoring tools, plus optional online media discovery sources. The [overview](index.md#what-it-works-with) lists them all.

## Does BrewDash work on an unrooted LG TV?

No. The documented installation requires a rooted TV with Homebrew Channel installed. webOS Dev Manager can manage both rooted and Developer Mode devices, but that does not make BrewDash compatible with an unrooted Developer Mode-only installation.

## Which webOS versions are supported?

The project documentation targets webOS 4 and later. Compatibility can still depend on the TV model, native runtime and available system libraries.

## Do I need webOS Dev Manager?

No. It is a convenient desktop GUI for installing an IPK. You can install BrewDash with webOS Dev Manager, Homebrew Channel or SSH. See [Installation](getting-started.md).

## Where do I download BrewDash?

Use the [GitHub Releases page](https://github.com/sodasoba1/BrewDash/releases) and download the ARM webOS `.ipk` asset. Do not download the repository source ZIP as the TV installer.

## Does BrewDash need an internet connection?

The local service screens connect to the server addresses you configure on your LAN. Online discovery rows use external sources such as TMDB, Trakt, TVmaze and AniList when enabled. You can use the local service integrations without configuring every online source. Provider-backed discovery naturally needs access to its provider.

## Can I use IP addresses instead of hostnames?

Yes. A LAN IP address is often the easiest way to avoid TV DNS-resolution problems. Do not use `localhost` or `127.0.0.1` for a server running on another device; those addresses refer to the TV from BrewDash.

## What ports do I need?

Typical defaults are:

| Service | Default port |
|---|---:|
| SABnzbd | 8080 |
| Radarr | 7878 |
| Sonarr | 8989 |
| Seerr / Overseerr / Jellyseerr | 5055 |
| Pi-hole web interface | 80 |
| NZBGet | 6789 |
| qBittorrent | 8080 |
| Transmission | 9091 |
| Deluge Web UI | 8112 |
| Prowlarr | 9696 |
| Tautulli | 8181 |
| Bazarr | 6767 |
| Uptime Kuma, dashdot | 3001 |
| MySpeed | 5216 |
| AdGuard Home, Grafana | 3000 |
| Technitium DNS Server, Numa | 5380 |
| Blocky | 4000 |
| Prometheus | 9090 |

If you use a reverse proxy, configure the correct port and Base URL for that route. Your own service configuration may use different ports.

## Do I need API keys for every service?

No. SABnzbd, Radarr, Sonarr, Seerr and Pi-hole use the relevant API credential for their API connection. Some of the extra apps use a username and password instead, and some have no login at all; [Connecting services](services.md) says which. TVmaze and AniList do not require a user key. TMDB and Trakt credentials are optional and depend on which online lists you want to use. A release build may include a built-in TMDB key.

## Does BrewDash support Pi-hole v5 and v6?

Yes. BrewDash detects the Pi-hole API version during the connection test. The credential setup differs: Pi-hole v5 uses its API token; v6 uses an app password.

## Can I configure BrewDash without typing with the TV remote?

Yes. Open **Settings → Set up with your phone**, scan the QR code with a phone on the same trusted local network, and configure services in the browser. The phone page is temporary and runs on the TV. See [Phone and QR setup](phone-setup.md).

## Why are some dashboard cards missing?

The dashboard adapts to configured integrations. A card may not appear until its service is enabled and the connection test succeeds. Online rows also depend on the relevant source being available and configured.

## Why do Seerr discovery rows look different from TMDB rows?

When Seerr is configured, its discovery rows replace corresponding TMDB rows. This avoids presenting duplicate discovery sources for the same categories.

## Can I rearrange the dashboard?

Yes. Focus a card and hold **OK** to open its options. Move it, make it full or half width, hide it, restore hidden cards, or reset the layout. The layout is saved in BrewDash settings. See [Dashboard and layout](dashboard.md).

## Can BrewDash add movies and series?

From supported discovery and search results, BrewDash can open the Radarr or Sonarr add flow, including quality profile and root-folder selection. If Seerr is configured, new titles can instead open the Seerr request flow. BrewDash does not replace the configuration or library management provided by those server applications.

## Does BrewDash control my downloads?

Yes. SABnzbd, NZBGet, qBittorrent, Transmission and Deluge can be paused, resumed, reordered and speed-limited from the TV, and single downloads removed. Deleting can also delete the files; it always asks first, so read the question.

## Can I change how BrewDash looks?

Yes. **Settings → Appearance** has themes, accent colours, text size, animations and a screen dimmer. See [Appearance](screens.md#appearance).

## BrewDash feels slow on my TV. What can I do?

Under **Settings → Appearance**, turn **Animations** off and set **Refresh rate** to relaxed. Hiding dashboard cards you don't use also helps.

## Is the phone QR page encrypted?

No. The companion page uses HTTP on the local network. Its random session token restricts access, but it does not encrypt traffic. Use it only on a trusted LAN and never expose or port-forward its temporary port. See [Privacy and security](privacy.md).

## Where are API keys stored?

Saved API keys and passwords are stored locally in BrewDash's app settings on the TV. The phone companion shows masked saved credentials rather than returning the full secrets to the browser. See [Privacy and security](privacy.md).

## How do I update BrewDash?

Download the newer ARM IPK from [Releases](https://github.com/sodasoba1/BrewDash/releases) and install it over the existing version using the same method you used originally. See [Updating BrewDash](getting-started.md#updating-brewdash).

## Where can I report a bug?

Open a [GitHub issue](https://github.com/sodasoba1/BrewDash/issues). Include the app version, TV model, webOS version, affected screen and steps to reproduce. Remove API keys, passwords, tokens, private addresses and other personal details first.

## Where can I find the API details and build instructions?

The repository contains the [service API map](https://github.com/sodasoba1/BrewDash/blob/main/docs/api-map.md), [build instructions](building.md), source code and screenshot tooling. These are developer references; the pages in this documentation site are the user guide.
