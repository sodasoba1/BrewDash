# Service API map

Sources: official repos read 2026-11-27. Sonarr/Sonarr@03f822c (`src/Sonarr.Api.V3/openapi.json`, V5 also present), Radarr/Radarr@401f1af (`src/Radarr.Api.V3/openapi.json`), seerr-team/seerr@f9be068 (`seerr-api.yml`), sabnzbd/sabnzbd@89000d5 (`sabnzbd/api.py`).
URL shape: `http(s)://IP[:port]/<baseurl>` + path. Base URL may be empty (Seerr at `/`).

| Screen | Sonarr (X-Api-Key) | Radarr (X-Api-Key) | Seerr (X-Api-Key, prefix `/api/v1`) | SABnzbd (`/api?apikey=&output=json&mode=`) |
|---|---|---|---|---|
| Connection test | `/api/v3/system/status` | `/api/v3/system/status` | `/status`, `/auth/me` | `version`, then `queue` (key check) |
| Dashboard tile | `/api/v3/queue/status`, `/api/v3/calendar`, `/api/v3/health` | same | `/request/count` | `queue` (speed, left, paused, diskspace) |
| Queue | `/api/v3/queue` (Luma uses `/api/v5/queue`) | `/api/v3/queue` | n/a | `queue`, `pause`, `resume`, `queue&name=delete` |
| Calendar | `/api/v3/calendar?start=&end=` | `/api/v3/calendar?start=&end=` | n/a | n/a |
| Missing / wanted | `/api/v3/wanted/missing` | `/api/v3/wanted/missing` | n/a | n/a |
| Library grid | `/api/v3/series`, posters `/api/v3/mediacover/{id}/poster.jpg` | `/api/v3/movie`, `/api/v3/mediacover/{id}/poster.jpg` | n/a | n/a |
| Requests | n/a | n/a | `/request?filter=pending`, `POST /request/{id}/approve`, `/decline` | n/a |
| History / stats | `/api/v3/history` | `/api/v3/history` | n/a | `history`, `server_stats` |
| Disk space | `/api/v3/diskspace` | `/api/v3/diskspace` | n/a | from `queue` |


## Notes (added 2026-11-27)
- The docs sites N linked (sonarr.tv/docs/api, radarr.video/docs/api, seerr.dev) render the same openapi/yml files listed above; sabnzbd.org/wiki/configuration/5.1/api documents `sabnzbd/api.py`.
- Sonarr develop ships a full `/api/v5` (calendar, queue, wanted, history, series, mediacover, health, diskspace, system/status). Plan: read `/api/v3/system/status` first, use v5 when the server supports it, else v3 (Luma already calls `/api/v5/queue`).
