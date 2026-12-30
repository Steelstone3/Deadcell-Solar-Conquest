use crate::systems::spawn_universe::{
    spawn_planets::spawn_planets_on_client_connected, spawn_space::spawn_space_on_client_connected,
    spawn_stars::spawn_stars_on_client_connected,
};
use bevy::app::{App, Plugin, Update};

pub struct RunningPlugin;

impl Plugin for RunningPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, spawn_space_on_client_connected);
        app.add_systems(Update, spawn_stars_on_client_connected);
        app.add_systems(Update, spawn_planets_on_client_connected);
    }
}
