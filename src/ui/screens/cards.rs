//! What each applet's dashboard card shows: a status line, three numbers and a few rows.
//! `fetch` runs on a worker thread, so it only returns plain data; colours are chosen at draw
//! time from the `Tone`, because the palette belongs to the UI thread.
use crate::core::config::{ServiceConfig, ServiceKind};
use crate::core::http::Transport;
use crate::domain::api::ApiResult;
use crate::graphics::renderer::Color;
use crate::ui::{format, theme::*};

pub use crate::domain::panel::Tone;

pub fn tone_colour(tone: Tone) -> Color {
    tone.colour()
}

impl Tone {
    pub fn colour(self) -> Color {
        match self {
            Tone::Good => ACCENT(),
            Tone::Warn => ORANGE(),
            Tone::Bad => RED(),
            Tone::Plain => TEXT(),
            Tone::Muted => MUTED(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardData {
    /// One line under the title.
    pub status: String,
    pub tone: Tone,
    /// Value and label, three of them.
    pub stats: [(String, String, Tone); 3],
    /// Up to three lines: name, detail, tone of the detail.
    pub rows: Vec<(String, String, Tone)>,
}

fn stat(value: impl Into<String>, label: &str) -> (String, String, Tone) {
    (value.into(), label.to_owned(), Tone::Plain)
}

fn stat_tone(value: impl Into<String>, label: &str, tone: Tone) -> (String, String, Tone) {
    (value.into(), label.to_owned(), tone)
}

fn row(name: &str, detail: impl Into<String>, tone: Tone) -> (String, String, Tone) {
    (name.to_owned(), detail.into(), tone)
}

fn percent(p: f32) -> String {
    format!("{:.0}%", p * 100.)
}

pub fn fetch(kind: ServiceKind, t: &dyn Transport, c: &ServiceConfig) -> ApiResult<CardData> {
    use crate::domain as d;
    Ok(match kind {
        ServiceKind::Qbittorrent => {
            let o = d::qbittorrent::overview(t, c)?;
            let active = o.torrents.iter().filter(|x| !x.done()).count();
            let tone = if o.transfer.connection == "connected" {
                Tone::Good
            } else {
                Tone::Warn
            };
            CardData {
                status: format!("qBittorrent {} · {}", o.version, o.transfer.connection),
                tone,
                stats: [
                    stat(format::speed(o.transfer.dl_speed as f64), "Download"),
                    stat(format::speed(o.transfer.up_speed as f64), "Upload"),
                    stat(active.to_string(), "Downloading"),
                ],
                rows: o
                    .torrents
                    .iter()
                    .filter(|x| !x.done())
                    .take(3)
                    .map(|x| row(&x.name, percent(x.progress), Tone::Muted))
                    .collect(),
            }
        }
        ServiceKind::Transmission => {
            let o = d::transmission::overview(t, c)?;
            CardData {
                status: format!("Transmission {}", o.version),
                tone: Tone::Good,
                stats: [
                    stat(format::speed(o.stats.dl_speed as f64), "Download"),
                    stat(format::speed(o.stats.up_speed as f64), "Upload"),
                    stat(o.stats.active.to_string(), "Active"),
                ],
                rows: o
                    .torrents
                    .iter()
                    .filter(|x| x.status == 4)
                    .take(3)
                    .map(|x| row(&x.name, percent(x.progress), Tone::Muted))
                    .collect(),
            }
        }
        ServiceKind::Deluge => {
            let o = d::deluge::overview(t, c)?;
            CardData {
                status: format!("Deluge {}", o.version),
                tone: Tone::Good,
                stats: [
                    stat(format::speed(o.stats.dl_speed as f64), "Download"),
                    stat(format::speed(o.stats.up_speed as f64), "Upload"),
                    stat(o.stats.connections.to_string(), "Connections"),
                ],
                rows: o
                    .torrents
                    .iter()
                    .filter(|x| x.state == "Downloading")
                    .take(3)
                    .map(|x| row(&x.name, percent(x.progress), Tone::Muted))
                    .collect(),
            }
        }
        ServiceKind::Prowlarr => {
            use d::prowlarr::IndexerState as S;
            let o = d::prowlarr::overview(t, c, format::now())?;
            let (ok, blocked, off) = (o.count(S::Ok), o.count(S::Blocked), o.count(S::Disabled));
            CardData {
                status: format!("Prowlarr {}", o.version),
                tone: if blocked > 0 || !o.health.is_empty() {
                    Tone::Warn
                } else {
                    Tone::Good
                },
                stats: [
                    stat(ok.to_string(), "Working"),
                    stat_tone(
                        blocked.to_string(),
                        "Blocked",
                        if blocked > 0 { Tone::Bad } else { Tone::Plain },
                    ),
                    stat(off.to_string(), "Disabled"),
                ],
                rows: o
                    .indexers
                    .iter()
                    .filter(|x| x.state != S::Ok)
                    .take(3)
                    .map(|x| {
                        let (text, tone) = if x.state == S::Blocked {
                            ("Blocked", Tone::Bad)
                        } else {
                            ("Disabled", Tone::Muted)
                        };
                        row(&x.name, text, tone)
                    })
                    .collect(),
            }
        }
        ServiceKind::Tautulli => {
            let o = d::tautulli::overview(t, c)?;
            let a = &o.activity;
            CardData {
                status: format!("Tautulli {}", o.version),
                tone: Tone::Good,
                stats: [
                    stat(a.sessions.len().to_string(), "Streams"),
                    stat(a.transcode.to_string(), "Transcoding"),
                    stat(
                        format!("{:.1} Mbps", a.total_kbps as f64 / 1000.),
                        "Bandwidth",
                    ),
                ],
                rows: a
                    .sessions
                    .iter()
                    .take(3)
                    .map(|s| row(&format!("{} · {}", s.user, s.title), &s.state, Tone::Muted))
                    .collect(),
            }
        }
        ServiceKind::Bazarr => {
            let o = d::bazarr::overview(t, c)?;
            let throttled = o.providers.iter().filter(|p| p.throttled()).count();
            CardData {
                status: format!("Bazarr {}", o.version),
                tone: if throttled > 0 || !o.health.is_empty() {
                    Tone::Warn
                } else {
                    Tone::Good
                },
                stats: [
                    stat(o.episodes.to_string(), "Episodes missing"),
                    stat(o.movies.to_string(), "Movies missing"),
                    stat_tone(
                        throttled.to_string(),
                        "Providers paused",
                        if throttled > 0 {
                            Tone::Warn
                        } else {
                            Tone::Plain
                        },
                    ),
                ],
                rows: o
                    .missing
                    .iter()
                    .take(3)
                    .map(|m| row(&m.title, &m.detail, Tone::Muted))
                    .collect(),
            }
        }
        ServiceKind::UptimeKuma => {
            use d::uptimekuma::Status as S;
            let o = d::uptimekuma::overview(t, c)?;
            let down = o.count(S::Down);
            CardData {
                status: format!("Uptime Kuma {}", o.version),
                tone: if down > 0 { Tone::Bad } else { Tone::Good },
                stats: [
                    stat(o.count(S::Up).to_string(), "Up"),
                    stat_tone(
                        down.to_string(),
                        "Down",
                        if down > 0 { Tone::Bad } else { Tone::Plain },
                    ),
                    stat(o.count(S::Pending).to_string(), "Pending"),
                ],
                rows: o
                    .monitors
                    .iter()
                    .filter(|m| m.status != S::Up)
                    .take(3)
                    .map(|m| {
                        let tone = if m.status == S::Down {
                            Tone::Bad
                        } else {
                            Tone::Warn
                        };
                        row(&m.name, format!("{:?}", m.status), tone)
                    })
                    .collect(),
            }
        }
        ServiceKind::Dashdot => {
            let i = d::dashdot::info(t, c)?;
            let l = d::dashdot::load(t, c)?;
            let pct = |v: Option<f64>| v.map_or("–".to_owned(), |v| format!("{v:.0}%"));
            let used = |v: Option<f64>, total: f64| {
                v.filter(|_| total > 0.)
                    .map_or("–".to_owned(), |v| format!("{:.0}%", v / total * 100.))
            };
            CardData {
                status: format!("{} · {} cores", i.os, i.cores),
                tone: Tone::Good,
                stats: [
                    stat(pct(l.cpu), "CPU"),
                    stat(used(l.ram, i.ram_total), "Memory"),
                    stat(used(l.storage, i.storage_total), "Storage"),
                ],
                rows: vec![
                    row(
                        "Network",
                        format!(
                            "↓ {}  ↑ {}",
                            format::speed(l.down.unwrap_or(0.)),
                            format::speed(l.up.unwrap_or(0.))
                        ),
                        Tone::Muted,
                    ),
                    row(
                        "Temperature",
                        l.temp.map_or("–".to_owned(), |v| format!("{v:.0} °C")),
                        Tone::Muted,
                    ),
                ],
            }
        }
        ServiceKind::Myspeed => {
            let o = d::myspeed::overview(t, c)?;
            let a = o.averages();
            let latest = o.latest();
            CardData {
                status: if o.running {
                    "Testing now".to_owned()
                } else if o.paused {
                    "Paused".to_owned()
                } else {
                    format!("{} tests", o.tests.len())
                },
                tone: if o.paused { Tone::Warn } else { Tone::Good },
                stats: [
                    stat(
                        latest.map_or("–".to_owned(), |x| format!("{:.0}", x.download)),
                        "Down Mbps",
                    ),
                    stat(
                        latest.map_or("–".to_owned(), |x| format!("{:.0}", x.upload)),
                        "Up Mbps",
                    ),
                    stat(
                        latest.map_or("–".to_owned(), |x| format!("{:.0} ms", x.ping)),
                        "Ping",
                    ),
                ],
                rows: vec![row(
                    "Average",
                    format!("↓ {:.0}  ↑ {:.0} Mbps", a.download, a.upload),
                    Tone::Muted,
                )],
            }
        }
        ServiceKind::Blocky
        | ServiceKind::Prometheus
        | ServiceKind::Grafana
        | ServiceKind::Numa => {
            let p = super::panel::spec(kind)
                .map(|spec| (spec.fetch)(t, c))
                .unwrap_or_else(|| Ok(Default::default()))?;
            let mut tiles = p.tiles.into_iter();
            let mut next = || tiles.next().unwrap_or_default();
            CardData {
                status: p.status,
                tone: p.tone,
                stats: [next(), next(), next()],
                rows: p
                    .lists
                    .into_iter()
                    .flat_map(|(_, rows)| rows)
                    .take(3)
                    .collect(),
            }
        }
        _ => CardData::default(),
    })
}
