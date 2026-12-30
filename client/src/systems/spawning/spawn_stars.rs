use crate::events::{
    spawn_animated_sprite_event::{SpawnAnimatedSprite, SpawnAnimatedSpriteEvent},
    spawn_sprite_event::SpawnSprite,
};
use bevy::ecs::{
    message::{MessageReader, MessageWriter},
    system::Commands,
};
use deadcell_solar_conquest_shared::messages::spawn_universe_events::SpawnStarEvent;

pub fn spawn_stars(
    mut commands: Commands,
    mut spawn_star_event: MessageReader<SpawnStarEvent>,
    mut spawn_animated_sprite_event: MessageWriter<SpawnAnimatedSpriteEvent>,
) {
    for message in spawn_star_event.read() {
        let star = message.star;

        spawn_animated_sprite_event.write(SpawnAnimatedSpriteEvent::spawn_animated_sprite(
            SpawnSprite {
                sprite_path: star.sprite_path.to_string(),
                size: star.size_component.size,
                transform: star.transform,
                entity: commands.spawn(star).insert(star.transform).id(),
            },
            SpawnAnimatedSprite {
                sprite_tile_size: 200,
                frame_timing: 0.1,
                frame_count: 50,
            },
        ));
    }
}

// TODO Client side
// spawn_sprite_event.write(SpawnAnimatedSpriteEvent::spawn_animated_sprite(
//     SpawnSprite {
//         sprite_path: star.sprite_path.to_string(),
//         size: star.size_component.size,
//         transform: star_transform,
//         entity: commands.spawn(star).insert(star_transform).id(),
//     },
//     SpawnAnimatedSprite {
//         sprite_tile_size: 200,
//         frame_timing: 0.1,
//         frame_count: 50,
//     },
// ));
