# Screens and controls

Every screenshot below is taken by the build against built-in mock servers, so the titles, numbers and addresses in them are made up.

## Using the remote

| Key | What it does |
| --- | --- |
| **Arrows** | Move between items |
| **OK** | Open or choose |
| **Hold OK** (half a second) | Options for the whole screen: filters, sorting, pausing everything, speed limits, upkeep; on a dashboard card, moving or hiding it; in the side menu, that entry's options |
| **Back** | Go back. From a section, Back opens the side menu; pressing Back twice on the Dashboard closes the app |
| **Play/Pause** | Pause or resume SABnzbd (on the dashboard and the SABnzbd screen) |
| **Colour keys** | Same as holding OK, on remotes that have them |
| **Page up / down** | Jump further in long lists |
| **Magic Remote** | Point to select, click to open, scroll with the wheel |

In a list, **OK** on a row opens what you can do with that row. A thin bar at the right edge shows that a list is longer than the screen.

The side menu holds Dashboard, Calendar, Settings and a screen for every app in use. A fresh install shows SABnzbd, Radarr, Sonarr, Seerr and Pi-hole. An app from **More services** (NZBGet, qBittorrent, Prowlarr, Tautulli, Bazarr, Transmission, Deluge, Uptime Kuma, dashdot, MySpeed, AdGuard Home, Technitium DNS Server, Blocky, Prometheus, Grafana, Numa) joins the menu once it is enabled, and a main app you switch off leaves it; so does one of the main five you never set up once you enable another app (someone who uses NZBGet instead of SABnzbd, for example). **My sites** appears once switched on.

SABnzbd, Radarr and Sonarr have a **Settings** tab as their last tab. It is a full window inside the app, with one row per action; **Hold OK** anywhere in the app jumps to it.

## Side menu

![The side menu](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/rail.png)

Press **Back** or **Left** at the left edge of any section to open the side menu. **Up** and **Down** pick a section, **OK** or **Right** opens it. **Back** in the side menu returns to the Dashboard; on the Dashboard, pressing **Back** twice closes the app. With more apps than fit, the menu scrolls.

**Hold OK** on an entry for its options: **Refresh now**, **Open web page** (the app's own web interface, in the TV's browser), **Test the connection** and **Settings**.

![An entry's options](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/rail-menu.png)

## Dashboard

The dashboard has its own page: see [Dashboard](dashboard.md).

## Search

![Search results](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/search.png)

Choose the search bar on the dashboard and type with the on-screen keyboard (or on your phone). Results come in rows:

- **In Radarr** and **In Sonarr:** titles in your libraries whose name matches. **OK** opens the movie or series.
- **Add or request** (with Seerr): new titles from Seerr. **OK** opens the Seerr detail page to request it.
- **Add a movie or series** (without Seerr): new titles found by Radarr and Sonarr. **OK** opens the add page.

**Up** and **Down** move between rows, **Left** and **Right** along a row, **Back** returns to the dashboard.

**The on-screen keyboard.** Arrows move over the letters, **OK** types one. The bottom row has **Space**, **Delete**, **Clear**, **Phone** and **Done**. **Play/Pause** also submits, **Back** cancels. **Phone** shows a QR code beside the keys for a page on your phone. In a search box (and other single fields) that page has one text box: what you send there is typed in and submitted, so a search runs straight away. It can only type, and closes with the keyboard. In an app's settings the page holds all the settings of that app instead. Either way it has its own address and token, separate from the setup page.

![The on-screen keyboard](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/keyboard.png)

## Calendar

![The calendar](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/calendar.png)

Upcoming episodes (from Sonarr, the next month) and movie releases (from Radarr, the next two months) in one list, grouped by day: Today, Tomorrow, then weekday and date. Each line says what it is: an episode with its air time or **Downloaded**, or a movie **In cinemas**, **Digital release** or **Physical release**.

- **Up** and **Down** scroll, **OK** opens the series or movie.
- **Hold OK** chooses what to show: **Everything**, **Episodes only** or **Movies only**.

## SABnzbd

![The SABnzbd queue](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/sabnzbd.png)

The top row shows the speed, what is left, the time left and free space. The tabs are **Queue**, **History**, **Statistics** and **Settings**; **Up** from a list goes to the tabs, **Left** and **Right** switch tabs. **Play/Pause** pauses or resumes all downloads anywhere on this screen.

- **Queue:** each download with its category, priority, size, progress and time left. **OK** offers **Pause** or **Resume**, **Move up**, **Move down**, **Move to top**, **Move to bottom**, **Priority**, **Category** and **Delete** (removes the download with its files, after asking).
- **History:** finished and failed downloads. **OK** offers **Retry** (failed downloads only) and **Delete from history**.
- **Statistics:** downloaded today, this week, this month and in total, a chart of the last two weeks, and your news servers. **OK** on a server turns it on or off.
- **Settings** (or **hold OK** anywhere): pause or resume all downloads, pause for 30 minutes, 1 hour or 3 hours, limit the speed to 75 %, 50 % or 25 % (or no limit), **Add NZB by URL**, **Retry everything that failed**, and clear the failed or completed downloads from the history (after asking; files stay).

![SABnzbd statistics and news servers](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/sabnzbd-stats.png)

![SABnzbd settings](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/sabnzbd-options.png)

## Radarr

![The Radarr library](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/radarr.png)

The header shows how many movies you have, how many are downloaded and missing, and the size on disk. The tabs are **Library**, **Queue**, **Calendar**, **History**, **Missing**, **System** and **Settings**.

- **Library:** a poster grid. Posters are marked **Missing**, **Unmonitored** or not yet released. Arrows move, **OK** opens the movie, **Up** from the top row goes to the tabs.
- **Queue:** what Radarr is downloading, with progress and warnings. **OK** offers **Remove from queue** or **Remove and blocklist**.
- **Calendar:** movies with a release in the next 90 days. **OK** opens the movie.
- **History:** recent grabs, imports and failures.
- **Missing:** monitored movies without a file. **OK** opens the movie.
- **System:** Radarr's version, branch, uptime, operating system, runtime and database, disk space, root folders and health checks.
- **Settings** (or **hold OK** anywhere): **Add a movie**, **Filter** (all, downloaded, missing, monitored, unmonitored), **Sort** (title, recently added, year, size on disk, rating), **Update library**, **Search all missing movies**, **Search for better quality** (movies below their profile's target) and **Check the indexers now**.

![Radarr settings](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/radarr-settings.png)

**A–Z jump.** When the library is sorted by title, an A–Z column runs down the right edge. Press **Right** at the end of a row to enter it, then **Up** and **Down** jump the grid to the first title with that letter (letters with no titles are skipped). **OK** or **Left** goes back to the grid. With the Magic Remote, point at a letter to jump.

![The A–Z jump](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/radarr-jump.png)

**Movie page.** Poster, year, age rating, runtime, rating, studio, quality, size, genres, overview and file name, with the buttons **Search** (automatic search), **Interactive search**, **Monitored**/**Not monitored** (OK toggles it), **Quality** (changes the quality profile; the file you have stays), **History** and **Delete** (**Remove from Radarr, keep files** or **Remove and delete files**). **Left** and **Right** move between buttons, **Back** returns.

![A movie in Radarr](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/radarr-detail.png)

![Choosing a quality profile](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/radarr-quality.png)

**Interactive search** asks every indexer (this can take a minute) and lists the releases with quality, size, indexer and age; rejected releases say why. **OK** on a release offers **Download this release**.

![Interactive search](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/radarr-releases.png)

**Adding a movie.** **Settings** → **Add a movie**, type a title, pick a result (titles you already have are marked **In library**), then choose the quality profile and root folder, and **Add and search now** or **Add without searching**.

## Sonarr

![The Sonarr library](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/sonarr.png)

Sonarr works like Radarr, with the same tabs (Library, Queue, Calendar, History, Missing, System, Settings) and the same A–Z jump. The header shows series, episodes downloaded and the size on disk. Posters show how many episodes are missing. The calendar covers the next 30 days, and **Missing** lists missing episodes.

**Settings** (or **hold OK**): **Add a series**, **Filter** (all series, missing episodes, continuing, ended), **Sort** (title, year, size on disk), **Update all series**, **Search all missing episodes**, **Search for better quality** and **Check the indexers now**.

**Series page.** Poster, year, age rating, network, rating, status, episode count, size, genres and overview, the buttons **Search all**, **Monitored**, **Quality**, **History** and **Delete**, and below them one line per season with its progress and monitoring. **Down** moves from the buttons to the seasons. **OK** on a season offers **Show episodes**, **Search this season** and **Monitor season**/**Stop monitoring**.

![A series in Sonarr](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/sonarr-series.png)

**Season page.** Every episode with its number, title, quality, air date and state. **OK** on an episode offers **Search now**, **Interactive search** and **Monitor**/**Stop monitoring**.

![A season's episodes](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/sonarr-season.png)

## Seerr

![Seerr discovery](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/seerr.png)

The tabs are **Discover**, **Requests**, **Issues** and **Search**.

- **Discover:** rows of trending, popular and upcoming movies and series. Posters say **Available** or **Requested** when they are. **OK** opens the title's page: a movie asks to confirm the request, a series opens a season picker (**OK** ticks seasons, then **Request N season(s)**).
  The page also shows the Rotten Tomatoes (critics and audience) and IMDb scores when Seerr has them.
- **Requests:** every request with who asked and its state. **Hold OK** switches between all requests and pending only. **OK** offers **Approve** and **Decline** (pending requests), **Try again** (failed requests) and **Delete request**.
- **Issues:** open issues. **OK** offers **Reply** (type a comment) and **Mark as resolved**.
- **Search:** opens the keyboard and shows matching movies and series.

![A title in Seerr with its scores](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/seerr-detail.png)

![Seerr requests](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/seerr-requests.png)

![Requesting seasons](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/seerr-season-picker.png)

## Pi-hole

![Pi-hole](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/pihole.png)

Queries and blocks today, the share blocked, domains on blocklists and active clients, a chart of the last 24 hours (blocked against all queries), the top blocked domains and the top clients. The corner shows the API version and whether blocking is on.

The buttons pause blocking for **5 minutes**, **30 minutes** or **1 hour**, or **Turn off** blocking; while it is paused or off, one button turns it back on. **Left** and **Right** move between buttons, **OK** chooses. **Hold OK** offers **Update block lists** and **Restart the DNS server** (Pi-hole v6). Works with Pi-hole v5 and v6.

## NZBGet

![NZBGet](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/nzbget.png)

Speed, what is left to download, free disk space, how many items are queued and the speed limit, with a line for paused post-processing, news servers and uptime. The corner shows whether it is downloading, paused or idle. Below, the **queue** (name, status, category, size and progress; a repairing or unpacking item says so) and the **history** (completed, warning or failed, with the reason). **Up** and **Down** move through the list in focus, **Right** goes to the history and **Left** back to the queue (and from the queue to the menu).

- **OK** on a download: **Pause** or **Resume**, **Move to the top**, **Move to the bottom** and **Delete** (after asking).
- **OK** on a history line: **Download again** and **Remove from the history**.
- **Hold OK:** pause or resume everything and limit the speed.

![A download's menu in NZBGet](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/nzbget-menu.png)

## qBittorrent

![qBittorrent](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/qbittorrent.png)

Download and upload speed, how many torrents are downloading, how many are completed, how many have errors, and the speed limits. The corner shows whether it is downloading, seeding or idle. Below, the torrents **still downloading** (name, state, speed, time left, category, size and progress) and the **completed** ones (state, upload speed, ratio, size). **Up** and **Down** move through the list in focus, **Right** goes to the completed list and **Left** back (and from the first list to the menu).

- **OK** on a torrent: **Pause** or **Resume**, **Category**, **Move to the top**, **Move to the bottom**, **Ask the trackers again**, **Check the files**, **Remove, keep files** and **Remove and delete files** (both removals ask first).
- **Hold OK:** **Pause all**, **Resume all**, **Alternative speed limits** (ticked while on) and **Download speed limit**.

![A torrent's menu in qBittorrent](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/qbittorrent-menu.png)

## Prowlarr

![Prowlarr](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/prowlarr.png)

How many indexers are on, how many are blocked, the searches and grabs Prowlarr has counted and the average response time. The corner says whether everything is healthy, indexers are blocked or Prowlarr reports warnings. Below, the **indexers** (name, working, blocked or off, protocol, privacy, searches, grabs, failures and response time; a blocked one says until when) with the problem ones first, and **health** (the warnings and errors Prowlarr shows). **Up** and **Down** move through the list in focus, **Right** goes to health and **Left** back to the indexers (and from the indexers to the menu). **OK** on an indexer offers **Test** and switching it on or off. **Hold OK** tests all indexers or sends them to the connected apps again.

## Tautulli

![Tautulli](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/tautulli.png)

How many streams are running, how many are direct and how many are transcoding, and the bandwidth Tautulli reports. The corner says who is watching. Below, **now playing** (title, play state, viewer, progress, direct play or transcode, player and bandwidth), **recently watched** (title, when, viewer and how much was watched) and **libraries** (how many movies, shows with episodes, artists with tracks). It refreshes every 10 seconds. **Up** and **Down** move through the list in focus, **Right** goes on to the next list and **Left** back (and from the first list to the menu). **OK** on a stream stops it, after asking (Plex allows this only with a Plex Pass). **Hold OK** refreshes the libraries.

## Transmission

![Transmission](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/transmission.png)

Download and upload speed, how many torrents are downloading, how many are completed, how many have errors, and the speed limit that applies now (the alternative limits when they are on). The corner shows whether it is downloading, seeding or idle. Below, the torrents **still downloading** (name, state, speed, time left, label, size and progress) and the **completed** ones (state, upload speed, ratio, size). A torrent with an error shows Transmission's own message in red. **OK** on a torrent offers starting or stopping it, its place in the queue, **Ask the trackers again**, **Check the files** and removing it (after asking). **Hold OK** starts or stops everything and switches the alternative speed limits.

## Deluge

![Deluge](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/deluge.png)

Download and upload speed, how many torrents are downloading, how many are completed, how many have errors, and the speed limits that apply. The corner shows whether it is downloading, seeding or idle. Below, the torrents **still downloading** (name, state, speed, time left, size and progress) and the **completed** ones (state, upload speed, ratio, size). A torrent in the error state shows Deluge's own message in red. **OK** on a torrent offers pausing or resuming it, its place in the queue, **Ask the trackers again**, **Check the files** and removing it (after asking). **Hold OK** pauses or resumes everything and sets the download speed limit. It refreshes every 5 seconds.

## Uptime Kuma

![Uptime Kuma](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/uptimekuma.png)

How many monitors are up, down, pending and under maintenance, and the average response time. The corner says whether everything is up. Below, every monitor with a coloured dot, its type and address, its state and the response time of the last check; monitors that are down come first, and a certificate that expires within 14 days is shown in orange.

## dashdot

![dashdot](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashdot.png)

Four cards for the server dashdot runs on: the processor (load, temperature when dashdot reports it, cores and threads), memory in use, storage with a gauge for every drive, and the network speed in each direction. The corner says whether the server answers, and the header names the operating system, the processor and how long the server has been up. The processor, memory and network charts grow while the screen is open. **Left** or **Back** returns to the side menu. **Up** and **Down** scroll the list and **Left** goes back to the menu. It refreshes every 15 seconds.

## MySpeed

![MySpeed](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/myspeed.png)

The latest download and upload speed, ping and the time of the last test, then two buttons: **Run a test now** and **Pause schedule** (it reads **Resume schedule** while paused). Below are a chart of recent tests (download and upload side by side), the averages with the best result and the number of tests counted, and the newest results; tests started by hand are marked "manual" and failed tests are left out of the numbers. The corner says whether tests are scheduled, paused or running. **Left** and **Right** move between the buttons, **OK** presses one, and **Left** or **Back** returns to the side menu. It refreshes every 30 seconds, and every 3 seconds while a test runs.

## AdGuard Home

![AdGuard Home](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/adguard.png)

Today's DNS queries, how many were blocked, the blocked share and the average response time, then the protection buttons: pause for **5 minutes**, **30 minutes** or **1 hour**, or **Turn off**. While protection is paused or off the first button turns it back on, and the corner shows the time left. Below are a chart of the last 24 hours (all queries and the blocked part) and the top queried domains, top blocked domains and busiest devices. **Left** and **Right** move between the buttons, **OK** presses one, and **Left** or **Back** returns to the side menu.

**Hold OK** for the options: **Block malware and phishing** and **Block adult sites** (ticked while on), **Update block lists** and **Clear the DNS cache**.

![AdGuard Home's options](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/adguard-options.png)

## Technitium DNS Server

![Technitium DNS Server](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/technitium.png)

The last day's DNS queries, how many were blocked and by how much, and how many clients asked, with a chart of the last 24 hours and the top queried domains, top blocked domains and busiest clients. The buttons pause blocking for **5 minutes**, **30 minutes** or **1 hour**. **Hold OK** switches **Blocking** off or on until you change it back, updates the block lists or clears the DNS cache.

## Blocky

![Blocky](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/blocky.png)

Whether blocking is on, the last day's queries, how many were blocked and answered from the cache, and the top domains, blocked domains and clients. The buttons are **Enable blocking**, **Pause 5 minutes**, **Pause 30 minutes**, **Refresh lists** and **Flush cache**. **Down** goes to the lists, **Left** and **Right** move between them.

## Numa

![Numa](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/numa.png)

Queries, blocked and cached answers, how many domains are listed and where the answers came from. The buttons switch blocking on or off, pause it for 5 or 30 minutes, resume it and clear the cache.

## Prometheus

![Prometheus](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/prometheus.png)

How many scrape targets are up and down and how many alerts are firing, with a list of the targets that are down and one of the alerts. **Reload configuration** makes Prometheus read its files again, when it was started with that allowed.

## Grafana

![Grafana](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/grafana.png)

The state of Grafana's database, and your dashboards and data sources. Read-only. **Up** and **Down** scroll a list, **Left** and **Right** move between them.

## Bazarr

![Bazarr](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/bazarr.png)

How many episodes and movies are still missing a subtitle, how many subtitle providers work, how many health issues Bazarr reports and how many announcements are waiting. The corner says whether there are health issues, paused providers or missing subtitles. Below, the **missing subtitles** (the first 30 episodes and 30 movies, with the languages that are missing; forced and hearing-impaired ones say so) and **providers and health** (Bazarr's health issues, then each provider: working, or paused with when it tries again). **Up** and **Down** move through the list in focus, **Right** goes to providers and health and **Left** back (and from the first list to the menu). **OK** on a missing subtitle searches for it now (for an episode, for its whole series). **Hold OK** lets paused providers try again or runs one of Bazarr's tasks.

## My sites

![My sites](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/sites.png)

Your own pages on the local network, such as a router page, a NAS or a custom dashboard (up to 24). **OK** opens a site; BrewDash keeps running behind it. **Hold OK** on a site offers **Open**, **Edit**, **Move up**, **Move down** and **Remove**. **Add a site** at the end asks for a name and an address. Sites can also be added on the phone page.

Only addresses on your local network are accepted: private IP addresses (`10.x`, `172.16–31.x`, `192.168.x`), and local names such as `nas.local`, `router.lan` or a name without dots. Public addresses are refused.

**Each site as its own TV app (optional).** Sites open in the TV's web browser. For a full-screen view without the browser's address bar, and a launcher icon per site, build and install a small web app for every site:

```sh
BREWDASH_TV_SSH=<ssh-host> sh tools/install-site-apps.sh
```

The script reads the site list from BrewDash's settings on the TV, builds one app per site (`app.brewdash.site.<name>`, made by `tools/site-apps.mjs`) and installs them. From then on BrewDash opens a site through its app, and falls back to the browser for sites without one. Run it again after adding or renaming sites. To build the apps without a TV, run `node tools/site-apps.mjs sites.json`, where `sites.json` is a list such as `[{"name": "NAS", "url": "http://nas.local:5000"}]`.

## Settings

![Settings](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/settings.png)

The left side lists each service in use with its address, connection state and version (the same apps as the side menu; the others wait under **More services**). Six rows show at a time; with more, the list scrolls with **Up** and **Down**. Below it, always in place, come **Online lists**, **More services**, **Set up with your phone**, **Appearance** and **About BrewDash** (**Right** from the phone button). The right side shows free space on each root folder Radarr and Sonarr store media in (each folder once, with its free and total space; when the server does not report a folder's size, the size of the drive it is on), using the full height of the screen. The header adds up the free and total space, counting each drive once. Without Radarr or Sonarr to ask, it explains the highlighted row instead: what the app is and what BrewDash shows of it. When there are more folders than fit, **Right** moves into the list, **Up** and **Down** scroll it and **Left** goes back. Radarr's and Sonarr's health checks are on the **System** tab of each app. While the phone page is open, the right side shows its QR code instead.

**A service.** **OK** on a service opens its fields (see [The fields](services.md#connection-fields)). **OK** on a field edits it with the keyboard or toggles it; **hold OK** on the API key or proxy password clears it. **Save and test** saves and shows the result. The box on the right explains the field in focus for that app: for example where in the app to find its API key, its default port, or which login it wants.

![Editing a service](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/settings-service.png)

**Online lists.** The TMDB key, the Trakt client ID, the TV schedule country and the age-rating country (picked from lists), with **Clear keys** and **Save**. See [Online lists](online-lists.md).

![Online lists settings](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/online-lists.png)

**More services.** Every app that is not in use yet: the extra apps (NZBGet, qBittorrent, Prowlarr, Tautulli, Bazarr, Transmission, Deluge, Uptime Kuma, dashdot, MySpeed, AdGuard Home, Technitium DNS Server, Blocky, Prometheus, Grafana and Numa) and any of the main five you have switched off, plus the **My sites** switch at the end. The list scrolls; the panel on the right says what the highlighted app is, what BrewDash shows of it, whether it is enabled and its default port. **OK** opens its fields; **OK** on My sites switches it on or off. Once an app is enabled it moves to the Settings list and gets its own screen in the menu.

![More services](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/more-services.png)

### Appearance

![Appearance settings](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/appearance.png)

**Settings** → **Appearance**. **Left** and **Right** change the setting in focus, and it applies at once, to every screen and to the phone pages.

| Setting | Choices |
| --- | --- |
| **Theme** | Midnight, OLED black, High contrast, Warm |
| **Accent colour** | The theme's own, or one you pick |
| **Text size** | Small, normal, large |
| **Animations** | On or off. Off makes screens, menus and lists jump straight into place, which can help on an older TV |
| **Dim the screen** | Never, or after 5 to 60 idle minutes, to spare an OLED panel |
| **Refresh rate** | Fast, normal or relaxed: how often every screen asks your servers for news |

**About BrewDash.** The version and licence, the TMDB notice and logo, credits for the other data sources, and the **Open-source licences** row. **OK** opens the licences, **Back** closes the page.

![About BrewDash](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/about.png)

**Open-source licences.** Everything that ships in the TV package: BrewDash itself, code from CouchDash and Luma, the SDL library, the Inter font, Ionicons and every Rust crate compiled into the app, each with its licence. **Up**/**Down** move through the list and **OK** opens an entry's licence text in full; there **Up**/**Down** scroll, **OK** or **Page Down** goes down a page and **Back** returns to the list.

![Open-source licences](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/licences.png)

![A licence text](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/licence-text.png)
