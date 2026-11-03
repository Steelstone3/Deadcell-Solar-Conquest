use bevy::{
    app::{Plugin, Update},
    ecs::schedule::IntoScheduleConfigs,
};

use crate::systems::{
    client::client_running::{receive_server_message_system, send_client_message_system},
    spawning::spawn_space::spawn_space,
};

pub struct RunningPlugin;

impl Plugin for RunningPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Update, send_client_message_system);
        app.add_systems(Update, (receive_server_message_system, spawn_space).chain());
    }
}
