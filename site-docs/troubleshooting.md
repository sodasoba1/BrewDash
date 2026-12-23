# Troubleshooting

Start by identifying where the failure occurs:

1. **Installation:** the desktop manager cannot connect, or the IPK install fails.
2. **Service connection:** BrewDash opens, but one integration reports an error.
3. **Navigation or data:** a screen opens but is empty, slow or behaves unexpectedly.
4. **Phone setup:** the QR code scans but the companion page does not load or save.

Use the relevant section below rather than changing several settings at once.

## Error messages

| Message | What to check |
| --- | --- |
| **Could not connect** | The IP address and port. Is the service running? Is the TV on the same network? On Windows, allow the app through the firewall. |
| **Host not found** | The hostname. Try the IP address instead. |
| **API key rejected** | Copy the key again from the service's settings; it must match exactly. |
| **The server redirects to HTTPS** | Turn on HTTPS. |
| **Not found here: check the base URL** | The base URL. Behind a reverse proxy it must match the app's own URL Base setting. |
| **Got a web page instead of the API** | Usually a wrong base URL, or a proxy login page. |
| **The proxy wants a login** | Fill in the proxy username and password. |
| **Login rejected** (NZBGet, qBittorrent, Transmission, Deluge) | The username or password. NZBGet: use the Control or Restricted login, not the Add one. qBittorrent: the Web UI login. Transmission: the login of its web interface. Deluge: the Web UI password only. |
| **Not connected to a daemon** (Deluge) | Open Deluge's Web UI and pick a daemon in the Connection Manager. |
| **API key rejected** (Uptime Kuma) | Create a key under Settings → API Keys in Uptime Kuma and paste it again. |
| **"Username or password rejected"** (AdGuard Home) | Enter the account you sign in to AdGuard Home with. |
| **"Password rejected"** (MySpeed) | Enter the password set in MySpeed, or clear the field if MySpeed has none. |
| **"This address does not look like dashdot"** | Check the address, port and base URL: dashdot's own page, not another app, must answer on it. |
| **Token rejected** (Technitium) | Create an API token under Administration → Sessions and enter it. Technitium 15 or later is needed. |
| **API key rejected (create a service account token …)** (Grafana) | Create a service account token with the Viewer role. A normal password does not work. |
| **Turn on torrent queueing in qBittorrent** | The queue order can only change while torrent queueing is on in qBittorrent's options. |
| **This needs Pi-hole 6 or later** | Pi-hole v5 cannot update its lists or restart its DNS server from its API. |
| **Transmission refused this address** | Transmission's RPC whitelist or host whitelist does not include the TV. Add the TV's address in Transmission's remote-access settings. |
| **Banned this address** (qBittorrent) | Too many failed logins. Wait, or clear the ban in qBittorrent, then try again. |
| **This address is Radarr, not Sonarr** | The address points at the wrong app. |

Other tips:

- `localhost` and `127.0.0.1` never work from the TV. Use the server's local IP address.
- If the phone page does not open, check that the phone is on the same network as the TV (not on mobile data or a guest network).
- Interactive searches ask every indexer and can take a minute.

## Installation problems

### webOS Dev Manager cannot connect to the TV

- Confirm the TV is powered on and connected to the same reachable LAN as the computer.
- Check the TV's current IP address in its network settings; DHCP may have changed it.
- Confirm you added the TV using the **rooted/SSH** connection type, not the Developer Mode connection type.
- Check the SSH port, username and authentication method against the connection you normally use.
- Test SSH access independently from the computer. If SSH itself cannot connect, Dev Manager will not be able to install the IPK.
- Check that the computer firewall or network isolation is not blocking the connection.

### The IPK is rejected or installation fails

- Download the ARM IPK asset from [BrewDash Releases](https://github.com/sodasoba1/BrewDash/releases), not the GitHub source ZIP.
- Make sure the download is complete and the filename ends in `.ipk`.
- Confirm the TV meets the rooted/Homebrew Channel requirement.
- Try installing the same IPK through Homebrew Channel or the documented SSH route to distinguish a Dev Manager connection problem from a package problem.

### BrewDash installs but will not launch

- Confirm the package is the ARM webOS build from the release.
- Restart the TV and try launching BrewDash again.
- If you have root access, inspect `brewdash.log` beside the app's settings directory. The install helper reports a common location such as `/media/developer/temp/app.brewdash.soda/`; the exact writable path can vary by installation.
- When reporting a launch failure, include BrewDash version, TV model, webOS version and the relevant log excerpt. Remove private addresses, keys and tokens.

## Service connection errors

| Message | Likely cause | What to check |
|---|---|---|
| **Could not connect** | Host, port, route or service availability problem. | Confirm the service is running, the address is correct and the TV can reach that host and port. |
| **Host not found** | DNS name cannot be resolved by the TV. | Try the server's LAN IP address instead of its hostname. |
| **API key rejected** | Missing, incorrect or stale API key. | Copy the key again from that service's settings. Check for accidental spaces or a key from a different instance. |
| **The server redirects to HTTPS** | The configured HTTP endpoint redirects to HTTPS. | Enable HTTPS in the BrewDash service settings and use the correct port. |
| **Not found here: check the base URL** | The API path does not match the service or proxy path. | Check the service's URL Base and the reverse-proxy route. |
| **Got a web page instead of the API** | The request reached a web page, login portal or wrong route rather than the API response. | Check host, port, base URL and proxy authentication. |
| **The proxy wants a login** | The reverse proxy requires authentication. | Enter the proxy username and password in that service's settings. |
| **This address is Radarr, not Sonarr** | A service entry points to the other *arr application. | Correct the host, port or base URL for the selected service. |

### Check the address format

Use the server's LAN address, not an address local to the server process:

- Correct example: `http://192.168.1.20:8989`
- Incorrect from the TV: `http://localhost:8989` or `http://127.0.0.1:8989`

Those loopback addresses refer to the TV itself when entered in BrewDash.

For a reverse proxy, the **Base URL** is the path prefix, for example `/sonarr`. The path configured in BrewDash must match the URL Base configured in the service and the proxy route. Leave the port blank only when the proxy is actually listening on the default HTTP/HTTPS port.

### Windows firewall

If the service runs on Windows, allow the relevant service or port through Windows Defender Firewall on the **Private** network profile. Do not expose the service to the public internet just to make the TV connect.

## Service-specific checks

### SABnzbd

- Default port: `8080`.
- Confirm SABnzbd is listening on the LAN interface, not only on loopback.
- Copy the API key from **Config → General → Security**.
- If the connection succeeds but the queue is empty, check the SABnzbd web interface directly to confirm there are active jobs.

### Radarr and Sonarr

- Default ports: Radarr `7878`, Sonarr `8989`.
- Copy each application's API key from **Settings → General → Security**.
- Check the configured URL Base if either app is behind a reverse proxy.
- The Settings screen also reports root-folder free space and health checks for Radarr and Sonarr; open the relevant server's own UI for the full diagnostic message.

### Seerr, Overseerr and Jellyseerr

- Default port: `5055`.
- Copy the API key from **Settings → General**.
- Confirm the configured address points to Seerr itself, not to Radarr or Sonarr.
- If Seerr is behind a reverse proxy, check the proxy path and authentication.

### Pi-hole

- BrewDash supports Pi-hole v5 and v6 and detects the API version during the connection test.
- Typical web interface port: `80`.
- For v6, create an app password in **Settings → Web interface / API**.
- For v5, use the API token from **Settings → API → Show API token**.
- If statistics load but blocking controls fail, verify that the credential has the required permissions in Pi-hole.

### Blocky, Prometheus and Numa

- They have no login of their own. If one asks for a login, a reverse proxy in front of it does.
- Blocky's numbers are empty while its statistics are switched off; the screen says so.
- Reloading Prometheus' configuration needs `--web.enable-lifecycle`.

### A button did nothing

BrewDash shows a message at the bottom of the screen after every action, with the app's own reason if it refused. Actions that take long on the server (updating block lists, searching subtitles) say they have started; check the result in the app itself.

## Data or navigation problems

### A card or service is missing

BrewDash adapts the dashboard to configured integrations. Check **Settings** and make sure the service is enabled and its connection test succeeds. Some cards only appear when their source service or online data source is configured.

### Online discovery rows are empty

- Check the relevant source under **Settings → Online lists**.
- Add a TMDB key or Trakt client ID if you want to use those providers directly.
- TVmaze and AniList do not require a user key.
- If Seerr is configured, its discovery rows replace corresponding TMDB rows.
- Check the selected TV schedule country and age-rating country.

### Search or interactive release search is slow

Interactive release search queries the configured indexers. It can take a minute or longer depending on the indexers and server. A slow result here does not necessarily mean the TV has lost its connection.

### A title or episode is missing

Check the source application directly:
- Movies and movie availability come from Radarr.
- Series, seasons and episodes come from Sonarr.
- Requests and request status come from Seerr.
- Online discovery results depend on the configured provider and region.

BrewDash displays data supplied by those services; it does not repair their library, metadata or indexer configuration.

## Phone and QR setup

If the QR code scans but the page does not open:

- Keep the phone and TV on the same trusted local network.
- Make sure the phone is not using mobile data or an isolated guest Wi-Fi network.
- Check router settings for wireless/client isolation.
- Scan the QR code currently displayed on the TV. A previous session URL may have expired.
- Check that the firewall allows the phone to connect to the TV's temporary high-numbered port.

If the page opens but changes do not save, check that the temporary session is still active and use **Save and test** again. Start a new QR session if the old one has timed out.

The companion uses HTTP on the local network, not HTTPS. Do not port-forward its temporary port. See [Privacy and security](privacy.md).

## Still not fixed?

Open an [issue on GitHub](https://github.com/sodasoba1/BrewDash/issues) and include:

- BrewDash version.
- LG TV model and webOS version.
- Which screen or service is affected.
- The exact error text and steps that reproduce it.
- A redacted log excerpt, if available.

Never include API keys, passwords, session tokens, public IP addresses or screenshots showing private service details.
