use bevy::ecs::message::Message;
use deadcell_solar_conquest_shared::components::universe::{
    planet::Planet, space::Space, star::Star,
};

#[derive(Message)]
pub struct SpawnSpaceEvent {
    pub space: Space,
}

#[derive(Message)]
pub struct SpawnStarEvent {
    #[allow(dead_code)]
    pub star: Star,
}

#[derive(Message)]
pub struct SpawnPlanetEvent {
    #[allow(dead_code)]
    pub planet: Planet,
}
