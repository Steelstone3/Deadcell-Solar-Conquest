use bevy::{
    app::{App, Plugin, Update},
    ecs::schedule::{IntoScheduleConfigs, common_conditions::resource_exists},
};
use bevy_replicon_renet::RenetServer;

use crate::systems::server::server_running::{
    handle_events_system, receive_client_message_system, send_server_message_system,
};

pub struct ServerRunningPlugin;

impl Plugin for ServerRunningPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(handle_events_system);
        app.add_systems(
            Update,
            send_server_message_system.run_if(resource_exists::<RenetServer>),
        );
        app.add_systems(
            Update,
            receive_client_message_system.run_if(resource_exists::<RenetServer>),
        );
    }
}
