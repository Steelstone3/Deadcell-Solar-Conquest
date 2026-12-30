use crate::components::universe::{planet::Planet, space::Space, star::Star};
use bevy::ecs::message::Message;

#[derive(Message)]
pub struct SpawnSpaceServerEvent {
    pub client_id: u64,
}

#[derive(Message)]
pub struct SpawnSpaceEvent {
    pub space: Space,
}

#[derive(Message)]
pub struct SpawnStarServerEvent {
    pub client_id: u64,
}

#[derive(Message)]
pub struct SpawnStarEvent {
    pub star: Star,
}

#[derive(Message)]
pub struct SpawnPlanetServerEvent {
    pub client_id: u64,
}

#[derive(Message)]
pub struct SpawnPlanetEvent {
    #[allow(dead_code)]
    pub planet: Planet,
}
