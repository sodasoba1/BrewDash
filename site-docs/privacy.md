# Privacy and security

BrewDash is designed to communicate with the services configured by the user.

## Local service connections

- BrewDash connects to the hostnames and addresses entered in its settings.
- Optional online-list integrations connect to their respective providers.
- API keys and passwords are stored on the TV in app settings storage.
- The phone companion receives masked settings, not full saved API keys or passwords.
- BrewDash does not follow redirects while carrying an API key, preventing a key from being forwarded to another host through a redirect.

## QR phone companion

The companion page is a temporary web server on the TV's private LAN address. Its session URL contains a random token; requests without the matching token are rejected. The server stops after 15 minutes without a request.

The page uses no-store caching and a no-referrer policy. Saved secrets are not sent back to the browser; masked values are shown instead. The pages opened from the on-screen keyboard are separate servers with their own token: one can only type, the other can only read and change the one app you are setting up.

**The companion connection uses HTTP, not HTTPS.** The token is an access check, not encryption. Use it only on a trusted local network. Do not port-forward the companion port or expose it to the public internet.

## Online data sources

Online lists send requests to the selected provider APIs. They send a generic app name, never anything about you or your media library.

## Reporting issues

Use placeholder addresses and sample credentials. Never include API keys, passwords, private tokens, real public IP addresses or screenshots containing private server information.

BrewDash is not affiliated with SABnzbd, NZBGet, qBittorrent, Transmission, Deluge, Radarr, Sonarr, Prowlarr, Bazarr, Seerr, Tautulli, Uptime Kuma, dashdot, MySpeed, AdGuard Home, Technitium DNS Server, Blocky, Prometheus, Grafana, Numa, Pi-hole, TMDB, Trakt, TVmaze, AniList or LG. All names and trademarks belong to their owners and are used only to say which apps BrewDash connects to.
