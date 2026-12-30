use crate::{
    assets::sprites::star_sprites::StarSprites, components::size_component::SizeComponent,
    resources::constants::SPACE_TILE_SIZE,
};
use bevy::{ecs::component::Component, math::Vec2, transform::components::Transform};
use serde::{Deserialize, Serialize};

const SIZE: f32 = SPACE_TILE_SIZE * 4.0; // minimum size
const STAR_SIZE: Vec2 = Vec2::new(SIZE, SIZE);

#[derive(Component, Debug, Clone, Copy, Deserialize, Serialize)]
pub struct Star {
    pub sprite_path: StarSprites,
    pub transform: Transform,
    pub size_component: SizeComponent,
}

impl Star {
    pub fn new(sprite_path: StarSprites) -> Self {
        Self {
            sprite_path,
            size_component: SizeComponent {
                size: STAR_SIZE,
                z_index: 1.0,
            },
            transform: Default::default(),
        }
    }
}
