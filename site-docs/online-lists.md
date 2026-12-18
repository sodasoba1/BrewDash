# Online lists

Dashboard rows can show lists from the internet. When Seerr is set up, the trending, popular and upcoming rows come from Seerr instead, so no TMDB key is needed:

| Source | Needs | Shows |
| --- | --- | --- |
| TVmaze | nothing | Tonight's TV schedule for your country |
| AniList | nothing | Trending and this season's anime |
| TMDB | built in on release builds, or your own free API key or read access token | Trending, popular and upcoming movies and series |
| Trakt | your own free client ID | The most anticipated movies and series |

Add keys in **Settings** → **Online lists**, or on the phone page. The TV schedule country and the age-rating country (UK or US) are picked from lists there.

- **TMDB:** release builds can include a built-in key (see Building). To use your own, create a free account at themoviedb.org, then open **Settings** → **API** and copy the API key or the read access token.
- **Trakt:** create a free account at trakt.tv, open **Settings** → **Your API Apps** → **New Application**, and copy the **Client ID**. The redirect URI can be `urn:ietf:wg:oauth:2.0:oob`.

## Credits

<img src="https://raw.githubusercontent.com/sodasoba1/BrewDash/main/assets/tmdb-logo.svg" alt="TMDB" height="20">

This product uses the TMDB API but is not endorsed or certified by TMDB. The TMDB logo is TMDB's official logo, used unchanged for this attribution.

- [TMDB](https://www.themoviedb.org): trending, popular and upcoming rows and age ratings.
- [TVmaze](https://www.tvmaze.com): tonight's TV schedule, licensed [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
- [AniList](https://anilist.co): trending and this season's anime.
- [Trakt](https://trakt.tv): the most anticipated movies and series.

The app shows the same credits, with the TMDB logo, under **Settings** → **About BrewDash**.
