# Dashboard

![The dashboard](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashboard.png)

BrewDash opens on the dashboard, a column of cards. A card is full width or half width: two half-width cards next to each other share a line, and a half-width card with no half-width neighbour stretches to the full width. **Up** and **Down** move between lines, **Left** and **Right** move inside a card and then to the card beside it, and **OK** opens what is focused. Cards for services you have not set up do not appear; instead a card at the bottom offers to set them up (**OK** goes to Settings).

Each card's header is one line: where the data comes from, then what the card shows ("From Seerr • Trending movies this week"). Under each poster is the title (up to two lines) and the year with the age rating, for example "2024 · 12A".

| Card | What it shows | OK |
| --- | --- | --- |
| **Search and shortcuts** | The search bar, then buttons: pause or resume downloads, search for missing movies, search for missing episodes, phone setup, My sites (while switched on). Buttons for services you have not set up are left out. **Down** moves from the search bar to the buttons. | The search bar opens the keyboard and then [Search](screens.md#search); a button does its job. |
| **SABnzbd** | Downloads per day for the last two weeks. **Play/Pause** pauses or resumes SABnzbd. Half width by default. | Opens SABnzbd. |
| **NZBGet** | Speed, what is left and the first downloads in the queue. Half width by default. | Opens NZBGet. |
| **Pi-hole**, **AdGuard Home**, **Technitium** | The day's queries, blocks and blocked share, and a 24-hour chart. | Opens the app. |
| **Airing next** | Sonarr episodes airing in the next two weeks. | Opens the series. |
| **Recently downloaded** | The latest imports from Radarr and Sonarr. | Opens the movie or series. |
| **Pending requests** | Seerr requests waiting for approval. | Approve, decline or delete. |
| **Coming soon** | Radarr movies with a cinema, digital or disc release in the next 90 days. | Opens the movie. |
| **Online rows** | Trending, popular and upcoming movies and series, the most anticipated titles, tonight's TV and anime (see [Online lists](online-lists.md)). Titles you already have are left out. | Opens a detail page (below). |
| **Missing movies** | Monitored Radarr movies without a file. | Opens the movie. |
| **One card per extra app** | qBittorrent, Transmission, Deluge, Prowlarr, Tautulli, Bazarr, Uptime Kuma, dashdot, MySpeed, Blocky, Prometheus, Grafana and Numa: its state, three key numbers and a few lines, such as active torrents, monitors that are down or firing alerts. | Opens the app. |

![Online rows on the dashboard](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashboard-rows.png)

![Cards for the extra apps](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashboard-apps.png)

**Adding from a row.** For a title you do not have, **OK** opens a detail page with the poster, year, age rating, runtime, genres and overview, and one button: **Add to Radarr…** or **Add to Sonarr…**, which asks for the quality profile and root folder. A title you already have shows **Open in library** instead. Without Radarr or Sonarr, the title opens in Seerr to request it.

![Adding a movie from a dashboard row](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashboard-add-movie.png)

**Arranging the dashboard.** **Hold OK** on a card:

- **Move** picks the card up: it is outlined and a bar at the bottom says what to do. **Left** and **Right** move it one place, **Up** and **Down** a whole line, and the other cards (and half-width pairs) re-arrange around it as it goes. **OK** puts it down there; **Back** puts everything back as it was.
- **Use the full width / Use half the width** sets the card's width. A half-width card shares its line with the half-width card next to it; when it has none (the next card is full width, or its partner is hidden) it stretches to the full width, and the menu title says "half width (full while alone)".
- **Hide this card** removes it. **Show hidden cards** brings cards back.
- **Reset the dashboard layout** returns to the original order and widths.

On the SABnzbd and Pi-hole cards the same menu also holds their options (pausing downloads or blocking). The search card is always full width.

![A dashboard card's options](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashboard-card-menu.png)

**Age ratings.** Online rows take their rating from TMDB in the country chosen in **Settings** → **Online lists** → **Age ratings** (UK or US; unset follows the TV schedule country). Radarr's own cards show Radarr's rating, which follows Radarr's certification country setting; Sonarr's metadata only has US TV ratings.
