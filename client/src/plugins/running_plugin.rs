use bevy::{
    app::{Plugin, Update},
    ecs::schedule::IntoScheduleConfigs,
};

use crate::systems::{
    animate::animate_sprites,
    camera::{
        camera_movement::camera_movement, camera_position_reset::camera_position_reset,
        camera_zoom_keyboard::camera_zoom_keyboard,
        camera_zoom_mouse_and_touchpad::camera_zoom_mouse_and_touchpad,
    },
    client::client_running::{receive_server_message_system, send_client_message_system},
    spawning::{spawn_planets::spawn_planets, spawn_space::spawn_space, spawn_stars::spawn_stars},
};

pub struct RunningPlugin;

impl Plugin for RunningPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Update, send_client_message_system);
        app.add_systems(Update, camera_zoom_keyboard);
        app.add_systems(Update, camera_zoom_mouse_and_touchpad);
        app.add_systems(Update, camera_movement);
        app.add_systems(Update, camera_position_reset);
        app.add_systems(Update, animate_sprites);
        app.add_systems(
            Update,
            (
                receive_server_message_system,
                spawn_space,
                spawn_stars,
                spawn_planets,
            )
                .chain(),
        );
    }
}
