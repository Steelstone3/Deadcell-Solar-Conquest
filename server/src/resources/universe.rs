use bevy::ecs::resource::Resource;
use deadcell_solar_conquest_shared::assets::{
    enum_random::RandomVariant,
    sprites::{
        planet_sprites::PlanetSprites, space_sprites::SpaceSprites, star_sprites::StarSprites,
    },
};
use rand::RngExt;

#[derive(Resource)]
pub struct Universe {
    pub random_space_sprite: SpaceSprites,
    #[allow(dead_code)]
    pub random_planet_sprites: Vec<PlanetSprites>,
    #[allow(dead_code)]
    pub random_star_sprites: Vec<StarSprites>,
}

impl Default for Universe {
    fn default() -> Self {
        let mut rng = rand::rng();
        let star_count = rng.random_range(1..=8);
        let planet_count = rng.random_range(1..=32);

        Self {
            random_space_sprite: SpaceSprites::random_variant(),
            random_planet_sprites: (0..planet_count)
                .map(|_| PlanetSprites::random_variant()) // or StarSprites::...
                .collect(),
            random_star_sprites: (0..star_count)
                .map(|_| StarSprites::random_variant()) // or StarSprites::...
                .collect(),
        }
    }
}
