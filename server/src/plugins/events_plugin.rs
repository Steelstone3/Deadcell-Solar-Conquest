use crate::events::spawn_world_events::SpawnSpaceEvent;
use bevy::app::Plugin;

pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_message::<SpawnSpaceEvent>();
    }
}
