# Connecting services

BrewDash connects directly to the local API exposed by each service. Use the server's LAN IP address or a hostname the TV can resolve.

![Editing service settings](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/settings-service.png)

## Connection fields

On first start BrewDash opens **Settings**. Each service has its own row with its connection state.

The quickest way to fill everything in is with your phone:

1. Choose **Set up with your phone**. A QR code appears.
2. Scan it with a phone on the same network. A private page opens, served by the TV.
3. Fill in each service and press **Save and test**. The result shows on the phone and the TV.

The page uses a new address and a one-time key each time, and closes after 15 idle minutes. Saved API keys and passwords are never sent back to the phone; they are shown masked (`••••••••a1b2`).

You can also edit every field on the TV: choose a service and use the on-screen keyboard.

| Field | What to enter |
| --- | --- |
| **Enabled** | Turn the service on or off without losing its settings. |
| **IP address or hostname** | The address of the computer running the service, for example `192.168.1.20` or `nas.local`. Not `localhost` or `127.0.0.1`: those mean the TV itself. You can also paste a full address such as `http://192.168.1.20:8989/sonarr`; BrewDash splits it up. |
| **Port** | The port the service listens on. Leave it empty if you reach the service through a reverse proxy on port 80 or 443. |
| **Base URL** | The path prefix if the service is not at the root, for example `/sonarr` behind a reverse proxy. Usually empty. |
| **HTTPS** | Turn on if the service uses `https://`. |
| **API key** | The service's API key (Pi-hole: app password or API token). |
| **Proxy username and password** | Only if a reverse proxy in front of the service asks for a login. |
| **Username and password** | NZBGet, qBittorrent, Transmission and Deluge only: the app's own login instead of an API key (Transmission: leave empty if it has no login; Deluge has a password only, leave the username empty). |

Select **Save and test** after editing. A successful test reports **Connected** and the service version where available.

## SABnzbd

1. **Address:** open SABnzbd in a browser on your computer and look at the address bar. Use your computer's local IP address, not `localhost`. The default port is **8080**.
2. **API key:** in SABnzbd open **Config** (the gear) → **General** → **Security** and copy the **API Key**.
3. **Listening address:** on the same page, check that SABnzbd listens on `0.0.0.0` (all addresses), not `localhost`, or other devices cannot reach it.
4. **Test:** press **Save and test**. "Connected" shows the SABnzbd version.

## Radarr

1. **Address:** the address of the computer running Radarr. The default port is **7878**.
2. **API key:** in Radarr open **Settings** → **General** → **Security** and copy the **API Key**. The key works even when Radarr asks for a login in the browser, so no username or password is needed.
3. **Test:** press **Save and test**. "Connected" shows the Radarr version.

## Sonarr

1. **Address:** the address of the computer running Sonarr. The default port is **8989**.
2. **API key:** in Sonarr open **Settings** → **General** → **Security** and copy the **API Key**.
3. **Test:** press **Save and test**. "Connected" shows the Sonarr version and whether the newer v5 API is available. Sonarr v3, v4 and v5 all work.

## Seerr, Overseerr or Jellyseerr

1. **Address:** the address of the computer running Seerr. The default port is **5055**. If Seerr is served at the root of a reverse proxy, leave the port and base URL empty.
2. **API key:** in Seerr open **Settings** → **General** and copy the **API Key**.
3. **Test:** press **Save and test**.

If Seerr's image caching is on, posters come from Seerr itself.

## Pi-hole

1. **Address:** the address of your Pi-hole, usually on port **80** with an empty base URL.
2. **Password:**
   - **Pi-hole v6:** in the Pi-hole web interface open **Settings** → **Web interface / API**, create an **app password** and use it here.
   - **Pi-hole v5:** open **Settings** → **API** → **Show API token** and use the token.
   - **No password:** if your Pi-hole has no password set, leave the field empty.
3. **Test:** press **Save and test**. BrewDash detects v5 or v6 by itself.

## NZBGet

1. **Address:** the address of the computer running NZBGet. The default port is **6789**.
2. **Login:** NZBGet signs in with a username and password, not an API key. In NZBGet open **Settings** → **Security** and use the **ControlUsername** and **ControlPassword** (the defaults are `nzbget` and `tegbzn6789`; change them). The *Restricted* login also works. The *Add* login does not: it can only add downloads, and BrewDash says so. If NZBGet's **ControlPassword** is empty, NZBGet has no login: leave both fields empty.
3. **Where:** NZBGet is under **Settings** → **More services** on the TV, or in the phone page's list.
4. **Test:** press **Save and test**. "Connected" shows the NZBGet version.

NZBGet is read-only in BrewDash for now. It works with the NZBGet 26 line (`nzbgetcom`) and earlier versions.

## qBittorrent

1. **Address:** the address of the computer running qBittorrent. The default port is **8080**.
2. **Web UI:** in qBittorrent open **Tools** → **Options** → **Web UI** and switch **Web User Interface (Remote control)** on.
3. **Login:** use the Web UI username and password (not an API key). If qBittorrent lets the TV in without a login (**Web UI** → **Bypass authentication for clients in whitelisted IP subnets**, with the TV's network listed), leave both fields empty: BrewDash then skips the login and says so if qBittorrent asks for one after all.
4. **Where:** qBittorrent is under **Settings** → **More services**, or in the phone page's list.
5. **Test:** press **Save and test**. "Connected" shows the qBittorrent version and its Web API version.

Pausing, resuming and removing act at once; removing always asks first, with a choice of keeping or deleting the downloaded files. BrewDash signs in once and keeps the session in memory only; if the session expires it signs in again. Too many wrong passwords get the TV's address banned by qBittorrent for a while: BrewDash says so and does not retry.

## Prowlarr

1. **Address:** the address of the computer running Prowlarr. The default port is **9696**.
2. **API key:** in Prowlarr open **Settings** → **General** → **Security** and copy the **API key**.
3. **Where:** Prowlarr is under **Settings** → **More services**, or in the phone page's list.
4. **Test:** press **Save and test**. "Connected" shows the Prowlarr version and API version.

Prowlarr is read-only in BrewDash for now. It uses Prowlarr's v1 API (Prowlarr 1.x to 3.x).

## Tautulli

1. **Address:** the address of the computer running Tautulli. The default port is **8181**.
2. **API key:** in Tautulli open **Settings** → **Web Interface** → **API**, make sure the API is enabled and copy the **API key**.
3. **Where:** Tautulli is under **Settings** → **More services**, or in the phone page's list.
4. **Test:** press **Save and test**. "Connected" shows the Tautulli version.

Tautulli is read-only in BrewDash for now. The key is sent in the address of each request, which every Tautulli version accepts; BrewDash never shows it in an error message or the log.

## Transmission

1. **Address:** the address of the computer running Transmission. The default port is **9091**.
2. **Remote access:** in Transmission switch **Allow remote access** on (Preferences → Remote, or `rpc-enabled` in `settings.json`). If it only accepts some addresses, add the TV's address to the allowed list.
3. **Login:** Transmission has no login unless you set one. Leave the username and password empty if it has none; otherwise use the same login as its web interface.
4. **Where:** Transmission is under **Settings** → **More services**, or in the phone page's list.
5. **Test:** press **Save and test**. "Connected" shows the Transmission version and its RPC version.

Transmission is read-only in BrewDash for now. Transmission asks every client for a session id and refuses a request without it: BrewDash gets the id from that first answer, keeps it in memory only and fetches a new one when it expires. Transmission 4.1 and later speak a newer protocol (JSON-RPC 2.0) next to the older one; BrewDash uses whichever the server announces. The address of the RPC endpoint is `/transmission/rpc` under the base URL.

## Deluge

1. **Address:** the address of the computer running Deluge's **Web UI** (`deluge-web`, or the Web UI plugin). The default port is **8112**.
2. **Password:** the Web UI password (the default is `deluge`, which you should change). Deluge has no username: leave it empty.
3. **Daemon:** open the Web UI once and pick a daemon in the Connection Manager. BrewDash never changes that choice and says so when the Web UI is not connected.
4. **Where:** Deluge is under **Settings** → **More services**, or in the phone page's list.
5. **Test:** press **Save and test**. "Connected" shows the Deluge version.

Deluge is read-only in BrewDash for now. BrewDash signs in through `/json` under the base URL, keeps the session cookie in memory only and signs in again when it expires. The password is sent in the request body, never in an address, and never shown in an error message or the log. Written against the Deluge 2 Web UI API; Deluge 1.3 is not tested.

## Uptime Kuma

1. **Address:** the address of Uptime Kuma. The default port is **3001**.
2. **API key:** in Uptime Kuma open **Settings** → **API Keys**, add a key and paste it into BrewDash's **API key** field. Once a key exists, Uptime Kuma accepts only keys on its metrics page. If **Disable Auth** is on in Uptime Kuma, leave the field empty.
3. **Where:** Uptime Kuma is under **Settings** → **More services**, or in the phone page's list.
4. **Test:** press **Save and test**. "Connected" shows the Uptime Kuma version.

Uptime Kuma is read-only in BrewDash for now. Its own API is Socket.IO, which BrewDash does not use; it reads the Prometheus page at `/metrics`, which lists every monitor. The key is sent in the `Authorization` header (HTTP Basic with an empty username), never in an address. A monitor that has never been checked shows no response time.

## dashdot

1. **Address:** the address of the computer running dashdot. The default port is **3001**.
2. dashdot has no login, so there is nothing else to fill in. The username and password fields are only for a reverse proxy that protects it.
3. **Where:** dashdot is under **Settings** → **More services**, or in the phone page's list.
4. **Test:** press **Save and test**. "Connected" shows the operating system dashdot reports.

dashdot is read-only in BrewDash. It only reports the current reading, so the charts are built from what the screen has seen since it was opened. A reading that dashdot has switched off shows a dash; the others still show.

## MySpeed

1. **Address:** the address of the computer running MySpeed. The default port is **5216**.
2. **Password:** MySpeed has no API key. Leave the field empty unless you set a password in MySpeed, then enter that password.
3. **Where:** MySpeed is under **Settings** → **More services**, or in the phone page's list.
4. **Test:** press **Save and test**. "Connected" shows the MySpeed version. A wrong password is reported as such.

**Run a test now** starts a speed test on the MySpeed server and **Pause schedule** stops the scheduled tests until you resume them. Both act at once, with no confirmation, and change only MySpeed's schedule.

## AdGuard Home

1. **Address:** the address of the computer running AdGuard Home. The default port is **3000**; the web page may be on port 80 if you finished setup with the default.
2. **Username and password:** the account you sign in to AdGuard Home with. They are sent as a normal login to that address only. If your AdGuard Home has no users (some routers run it that way), leave both empty.
3. **Where:** AdGuard Home is under **Settings** → **More services**, or in the phone page's list.
4. **Test:** press **Save and test**. "Connected" shows the AdGuard Home version; a wrong login is reported as such.

The buttons pause protection for 5 minutes, 30 minutes or 1 hour, or turn it off until you turn it back on. They act at once, with no confirmation, and change only AdGuard Home's filtering.

## Bazarr

1. **Address:** the address of the computer running Bazarr. The default port is **6767**.
2. **API key:** in Bazarr open **Settings** → **General** → **Security** and copy the **API key**.
3. **Where:** Bazarr is under **Settings** → **More services**, or in the phone page's list.
4. **Test:** press **Save and test**. "Connected" shows the Bazarr version.

Bazarr is read-only in BrewDash for now. The key is sent in the `X-API-KEY` header.

## Behind a reverse proxy

If all your apps share one address on port 80 or 443 and are told apart by path:

| App | Port | Base URL |
| --- | --- | --- |
| SABnzbd | empty | `/sabnzbd` |
| Sonarr | empty | `/sonarr` |
| Radarr | empty | `/radarr` |
| Seerr | empty | empty |
| NZBGet | empty | `/nzbget` |
| qBittorrent | empty | `/qbittorrent` |
| Prowlarr | empty | `/prowlarr` |
| Tautulli | empty | `/tautulli` |
| Bazarr | empty | `/bazarr` |
| Transmission | empty | `/transmission` |
| Deluge | empty | `/deluge` |
| Uptime Kuma | empty | `/uptimekuma` |
| dashdot | empty | `/dashdot` |
| MySpeed | empty | `/myspeed` |
| AdGuard Home | empty | `/adguard` |

Each app must also have its own **URL Base** set to the same path in its settings. If the proxy asks for a login, fill in the proxy username and password.

Apps that sign in with their own username and password (and Uptime Kuma, which sends its key in the same header) cannot also be put behind a proxy login in this version, because both logins would need the same `Authorization` header. NZBGet is the exception: it also reads its login from `X-Authorization`, so BrewDash sends the proxy login in `Authorization` and NZBGet's login in `X-Authorization`; fill in the proxy fields on NZBGet's screen. Whether your proxy passes `X-Authorization` through is up to it.
