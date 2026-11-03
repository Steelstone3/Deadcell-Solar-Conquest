use bevy::app::{App, Plugin, Update};

use crate::systems::{
    server::server_running::handle_events_system,
    spawn_universe::spawn_space::spawn_space_on_client_connected,
};

pub struct RunningPlugin;

impl Plugin for RunningPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(handle_events_system);
        app.add_systems(Update, spawn_space_on_client_connected);
    }
}
