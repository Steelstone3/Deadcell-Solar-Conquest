use bevy::app::Plugin;
use deadcell_solar_conquest_shared::messages::spawn_universe_events::{
    SpawnPlanetServerEvent, SpawnSpaceServerEvent, SpawnStarServerEvent,
};

pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_message::<SpawnSpaceServerEvent>();
        app.add_message::<SpawnStarServerEvent>();
        app.add_message::<SpawnPlanetServerEvent>();
    }
}
