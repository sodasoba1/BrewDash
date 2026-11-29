# Connecting services

BrewDash connects directly to the local API exposed by each service. Use the server's LAN IP address or a hostname the TV can resolve.

![Editing service settings](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/settings-service.png)

## Connection fields

| Field | What to enter |
|---|---|
| **Enabled** | Enable or disable the integration without deleting its saved settings. |
| **IP address or hostname** | The computer running the service, such as 192.168.1.20 or nas.local. Do not use localhost or 127.0.0.1; those refer to the TV. |
| **Port** | The service port. Leave blank when using a reverse proxy on port 80 or 443. |
| **Base URL** | Optional path prefix, for example /sonarr. Usually blank. |
| **HTTPS** | Enable if the service uses HTTPS. |
| **API key** | The service API key or token. |
| **Proxy username/password** | Only when the reverse proxy itself requires authentication. |

You can paste a full URL such as http://192.168.1.20:8989/sonarr; BrewDash separates the host, port and path. Select **Save and test** after editing. A successful test reports Connected and the service version where available.

## SABnzbd

- Default port: **8080**.
- Open **Config → General → Security** and copy the **API Key**.
- Ensure SABnzbd listens on an address reachable from the TV, not only localhost.

![SABnzbd screen](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/sabnzbd.png)

## Radarr

- Default port: **7878**.
- Open **Settings → General → Security** and copy the **API Key**.
- The API key is used for API access; the web UI login is not normally required.

![Radarr library](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/radarr.png)

## Sonarr

- Default port: **8989**.
- Open **Settings → General → Security** and copy the **API Key**.
- Sonarr v3, v4 and v5 are supported; BrewDash detects the available API version.

![Sonarr library](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/sonarr.png)

## Seerr, Overseerr and Jellyseerr

- Default port: **5055**.
- Open **Settings → General** and copy the **API Key**.
- Configure any reverse-proxy path or credentials if required.

![Seerr discovery](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/seerr.png)

## Pi-hole

BrewDash supports Pi-hole v5 and v6 and detects the version during the connection test. The typical web interface port is **80**.

- **Pi-hole v6:** open **Settings → Web interface / API**, create an app password and enter it in BrewDash.
- **Pi-hole v5:** open **Settings → API → Show API token** and enter the token.

![Pi-hole screen](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/pihole.png)

## Reverse proxy example

When services share one host and use URL paths:

| Service | Port | Base URL |
|---|---:|---|
| SABnzbd | blank | /sabnzbd |
| Sonarr | blank | /sonarr |
| Radarr | blank | /radarr |
| Seerr | blank | blank if served at proxy root |

The URL Base inside each app must match the proxy path. Enter proxy credentials only if the proxy requires a login.

## Optional online lists

Configure these separately under **Settings → Online lists** or from the phone page:

- **TMDB:** API key or read access token.
- **Trakt:** client ID.
- **TV schedule country:** region for the TVmaze schedule.
- **Age-rating country:** UK or US.

![Online lists settings](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/online-lists.png)

A release build may include a built-in TMDB key; a key entered in Settings takes priority. When Seerr is configured, its discovery rows replace corresponding TMDB rows.

## Verify

Return to Settings and check the connection state. The screen also shows Radarr and Sonarr root-folder free space and server health checks. If the test fails, see [Troubleshooting](troubleshooting.md).
