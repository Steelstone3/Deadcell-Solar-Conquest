use crate::events::{
    spawn_animated_sprite_event::{SpawnAnimatedSprite, SpawnAnimatedSpriteEvent},
    spawn_sprite_event::SpawnSprite,
};
use bevy::ecs::{
    message::{MessageReader, MessageWriter},
    system::Commands,
};
use deadcell_solar_conquest_shared::messages::spawn_universe_events::SpawnPlanetEvent;

pub fn spawn_planets(
    mut commands: Commands,
    mut spawn_planet_event: MessageReader<SpawnPlanetEvent>,
    mut spawn_animated_sprite_event: MessageWriter<SpawnAnimatedSpriteEvent>,
) {
    for message in spawn_planet_event.read() {
        let planet = message.planet;

        spawn_animated_sprite_event.write(SpawnAnimatedSpriteEvent::spawn_animated_sprite(
            SpawnSprite {
                sprite_path: planet.sprite_path.to_string(),
                size: planet.size_component.size,
                transform: planet.transform,
                entity: commands.spawn(planet).insert(planet.transform).id(),
            },
            SpawnAnimatedSprite {
                sprite_tile_size: 100,
                frame_timing: 0.1,
                frame_count: 50,
            },
        ));
    }
}
