use crate::components::map::planet::{PLANET_CLOSEST_DISTANCE_TO_STAR, Planet};
use crate::events::spawn_animated_sprite_event::SpawnAnimatedSprite;
use crate::events::spawn_sprite_event::SpawnSprite;
use crate::{
    events::spawn_animated_sprite_event::SpawnAnimatedSpriteEvent,
    queries::space_queries::StarQuery,
};
use bevy::{
    ecs::{message::MessageWriter, system::Commands},
    math::Quat,
    prelude::Query,
};
use rand::{RngExt, random};
use std::cmp;

pub fn spawn_resource_planets(
    mut commands: Commands,
    mut spawn_animated_sprite_event: MessageWriter<SpawnAnimatedSpriteEvent>,
    star_queries: Query<StarQuery>,
) {
    for star_query in star_queries.iter() {
        let mut rng = rand::rng();

        let number_of_planets = rng.random_range(3..6);

        for _ in 0..number_of_planets {
            let planet = Planet::new(random());
            let angle: f32 = rng.random_range(0.0..360.0);
            let mut transform = star_query
                .transform
                .with_rotation(Quat::from_rotation_z(angle.to_radians()));

            transform.translation +=
                transform.up() * PLANET_CLOSEST_DISTANCE_TO_STAR * rng.random_range(1.0..3.0)
                    + (cmp::max(
                        planet.size_component.size.x as u32,
                        planet.size_component.size.y as u32,
                    )) as f32;
            transform.translation.z = planet.size_component.z_index;

            spawn_animated_sprite_event.write(SpawnAnimatedSpriteEvent::spawn_animated_sprite(
                SpawnSprite {
                    sprite_path: planet.sprite_path.to_string(),
                    size: planet.size_component.size,
                    transform,
                    entity: commands.spawn(planet).id(),
                },
                SpawnAnimatedSprite {
                    sprite_tile_size: 100,
                    frame_timing: 0.1,
                    frame_count: 50,
                },
            ));
        }
    }
}
