use crate::{
    assets::sprites::planet_sprites::PlanetSprites, components::size_component::SizeComponent,
    resources::constants::SPACE_TILE_SIZE,
};
use bevy::{ecs::component::Component, math::Vec2, transform::components::Transform};
use rand::RngExt;
use serde::{Deserialize, Serialize};

pub const PLANET_CLOSEST_DISTANCE_TO_STAR: f32 = SIZE + SPACE_TILE_SIZE; // minimum distance
const SIZE: f32 = SPACE_TILE_SIZE * 2.0; // maximum size

#[derive(Component, Debug, Clone, Copy, Deserialize, Serialize)]
pub struct Planet {
    pub sprite_path: PlanetSprites,
    pub transform: Transform,
    pub size_component: SizeComponent,
}

impl Planet {
    pub fn new(sprite_path: PlanetSprites) -> Self {
        let mut rng = rand::rng();
        let planet_sprite_size: f32 = rng.random_range(SIZE * 0.25..SIZE);

        Self {
            sprite_path,
            size_component: SizeComponent {
                size: Vec2::new(planet_sprite_size, planet_sprite_size),
                z_index: 2.0,
            },
            transform: Default::default(),
        }
    }
}
