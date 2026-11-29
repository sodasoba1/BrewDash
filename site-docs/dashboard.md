# Dashboard and layout

The dashboard is a vertical set of cards. Available cards depend on which integrations are configured.

![Dashboard overview](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashboard.png)

## Cards

| Card | What it shows |
|---|---|
| **Search and shortcuts** | Search plus available shortcuts: pause/resume downloads, search missing movies or episodes, phone setup and My sites. |
| **Downloads and Pi-hole** | SABnzbd's two-week download chart and Pi-hole statistics / 24-hour chart. Either service fills the card if the other is not configured. |
| **Airing next** | Sonarr episodes airing in the next two weeks. |
| **Recently downloaded** | Latest imports from Radarr and Sonarr. |
| **Pending requests** | Seerr requests awaiting approval. |
| **Coming soon** | Radarr movie releases over the next 90 days. |
| **Online rows** | Trending, popular and upcoming titles, anticipated releases, tonight's TV and anime. |
| **Missing movies** | Monitored Radarr movies without a file. |

![Discovery rows](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashboard-rows.png)

## Navigate

- **Up / Down:** move between cards.
- **Left / Right:** move within a card.
- **OK:** open the focused item.
- **Hold OK:** open the card options menu.
- **Back:** open the side menu.

Cards for services that are not configured are omitted; BrewDash may show a setup prompt instead.

## Reorder, hide and restore cards

There is no separate layout editor. Change the layout directly from a card:

1. Focus the card you want to change.
2. Hold **OK**.
3. Choose **Move up** or **Move down** to change its position.
4. Choose **Hide this card** to remove it from the visible dashboard.
5. Choose **Show hidden cards** to restore hidden cards.
6. Choose **Reset the dashboard layout** to restore the default order and clear hidden-card choices.

The order and hidden-card list are saved in BrewDash settings and persist when the app is reopened.

## Downloads and Pi-hole

With both integrations configured, the card shows both panels side by side. With only one configured, that panel uses the available space. Play/Pause pauses or resumes all SABnzbd downloads. Hold OK for the service options.

## Add a title from a discovery row

Select a title to open its detail view. A title not already in the library can be added to Radarr or Sonarr, with a quality profile and root folder selection. If Seerr is configured, BrewDash can open the Seerr request flow instead.

![Add movie from dashboard](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/dashboard-add-movie.png)

Titles already in your library show **Open in library** instead of an add action.

## Age ratings

Online rows use TMDB ratings for the country selected in **Settings → Online lists → Age ratings** (UK or US). If unset, the schedule country is used. Radarr ratings follow Radarr's certification country setting. Sonarr metadata provides US TV ratings.
