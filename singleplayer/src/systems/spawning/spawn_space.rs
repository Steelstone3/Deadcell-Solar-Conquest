use crate::{
    assets::{enum_random::RandomVariant, sprites::space_sprites::SpaceSprites},
    components::map::space::Space,
    events::spawn_sprite_event::{SpawnSprite, SpawnSpriteEvent},
    resources::{constants::SPACE_TILE_SIZE, game_settings::GameSettings},
};
use bevy::{
    ecs::{
        message::MessageWriter,
        system::{Commands, Res},
    },
    math::Vec3,
    transform::components::Transform,
};

pub fn spawn_space(
    mut commands: Commands,
    mut spawn_sprite_event: MessageWriter<SpawnSpriteEvent>,
    game_settings: Res<GameSettings>,
) {
    let space = Space::new(SpaceSprites::random_variant());

    for x in -game_settings.map_size * game_settings.number_of_players as i32
        ..game_settings.map_size * game_settings.number_of_players as i32
    {
        for y in -game_settings.map_size * game_settings.number_of_players as i32
            ..game_settings.map_size * game_settings.number_of_players as i32
        {
            spawn_sprite_event.write(SpawnSpriteEvent::spawn_sprite(SpawnSprite {
                sprite_path: space.sprite_path.to_string(),
                size: space.size_component.size,
                transform: Transform {
                    translation: Vec3::new(
                        (x as f32 * SPACE_TILE_SIZE) + (SPACE_TILE_SIZE / 2.0),
                        (y as f32 * SPACE_TILE_SIZE) + (SPACE_TILE_SIZE / 2.0),
                        space.size_component.z_index,
                    ),
                    ..Default::default()
                },
                entity: commands.spawn(space).id(),
            }));
        }
    }
}
