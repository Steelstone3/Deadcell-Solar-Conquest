use crate::systems::spawn_universe::{
    spawn_planets::random_planet_distribution, spawn_space::create_solar_system,
    spawn_stars::random_star_distribution,
};
use bevy::ecs::resource::Resource;
use deadcell_solar_conquest_shared::components::universe::{
    planet::Planet, space::Space, star::Star,
};

#[derive(Resource)]
pub struct Universe {
    pub solar_system: Vec<Space>,
    pub random_stars: Vec<Star>,
    pub random_planets: Vec<Planet>,
}

impl Default for Universe {
    fn default() -> Self {
        Self {
            solar_system: create_solar_system(),
            random_stars: random_star_distribution(),
            random_planets: random_planet_distribution(),
        }
    }
}
