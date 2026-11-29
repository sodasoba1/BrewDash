# Online lists

Online lists add discovery and schedule rows to the dashboard. They are optional; local media integrations do not depend on them.

| Provider | Credentials | Data |
|---|---|---|
| **TVmaze** | None | Tonight's TV schedule for the selected country |
| **AniList** | None | Trending and current-season anime |
| **TMDB** | API key or read access token, unless supplied by the release build | Trending, popular and upcoming movies and series |
| **Trakt** | Client ID | Most anticipated movies and series |

When Seerr is configured, its trending, popular and upcoming rows replace the corresponding TMDB rows.

## Configure

Open **Settings → Online lists** on the TV or use the phone companion page.

![Online lists settings](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/online-lists.png)

- **TMDB:** create an account at [themoviedb.org](https://www.themoviedb.org), open Settings → API and copy the API key or read access token.
- **Trakt:** create an account at [trakt.tv](https://trakt.tv), open Settings → Your API Apps → New Application and copy the Client ID. The redirect URI can be <code>urn:ietf:wg:oauth:2.0:oob</code>.
- **TV schedule country:** select the region for the TVmaze schedule.
- **Age-rating country:** select UK or US.

A built-in TMDB key may be present in release builds. A key entered in Settings takes priority.

## Dashboard behaviour

Online rows omit titles already present in the local library. Selecting a title opens its detail page. Depending on configured services, the action is to open the library item, add it to Radarr/Sonarr or request it through Seerr.
