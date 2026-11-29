//! One module per section, plus pieces they share.
pub mod about;
pub mod calendar;
pub mod common;
pub mod dashboard;
pub mod online;
pub mod pihole;
pub mod radarr;
pub mod sabnzbd;
pub mod search;
pub mod seerr;
pub mod settings;
pub mod sites;
pub mod sonarr;

use super::{Screen, app::Section};

pub fn make(section: Section) -> Box<dyn Screen> {
    match section {
        Section::Dashboard => Box::new(dashboard::Dashboard::default()),
        Section::Sabnzbd => Box::new(sabnzbd::Sabnzbd::default()),
        Section::Radarr => Box::new(radarr::Radarr::default()),
        Section::Sonarr => Box::new(sonarr::Sonarr::default()),
        Section::Seerr => Box::new(seerr::Seerr::default()),
        Section::Settings => Box::new(settings::SettingsScreen::default()),
        Section::Calendar => Box::new(calendar::Calendar::default()),
        Section::Pihole => Box::new(pihole::Pihole::default()),
        Section::Sites => Box::new(sites::Sites::default()),
    }
}
