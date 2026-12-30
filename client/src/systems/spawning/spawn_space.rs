use crate::events::spawn_sprite_event::{SpawnSprite, SpawnSpriteEvent};
use bevy::ecs::{
    message::{MessageReader, MessageWriter},
    system::Commands,
};
use deadcell_solar_conquest_shared::messages::spawn_universe_events::SpawnSpaceEvent;

pub fn spawn_space(
    mut commands: Commands,
    mut spawn_space_event: MessageReader<SpawnSpaceEvent>,
    mut spawn_sprite_event: MessageWriter<SpawnSpriteEvent>,
) {
    for message in spawn_space_event.read() {
        let space = message.space;

        spawn_sprite_event.write(SpawnSpriteEvent::spawn_sprite(SpawnSprite {
            sprite_path: space.sprite_path.to_string(),
            size: space.size_component.size,
            transform: space.transform,
            entity: commands.spawn(space).id(),
        }));
    }
}
