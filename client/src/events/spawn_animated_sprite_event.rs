use crate::components::animation_timer::AnimationTimer;
use crate::events::spawn_sprite_event::SpawnSprite;
use bevy::ecs::message::Message;
use bevy::{
    asset::{AssetServer, Assets},
    ecs::{
        message::MessageReader,
        system::{Commands, Res, ResMut},
    },
    image::{TextureAtlas, TextureAtlasLayout},
    math::UVec2,
    sprite::Sprite,
};

#[derive(Message)]
pub struct SpawnAnimatedSpriteEvent {
    pub spawn_sprite: SpawnSprite,
    pub spawn_animated_sprite: SpawnAnimatedSprite,
}

impl SpawnAnimatedSpriteEvent {
    pub fn spawn_animated_sprite(
        spawn_sprite: SpawnSprite,
        spawn_animated_sprite: SpawnAnimatedSprite,
    ) -> Self {
        Self {
            spawn_sprite,
            spawn_animated_sprite,
        }
    }
}

pub struct SpawnAnimatedSprite {
    pub sprite_tile_size: u32,
    pub frame_timing: f32,
    pub frame_count: usize,
}

pub fn spawn_animated_sprite_event_handler(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut spawn_animated_sprite_events: MessageReader<SpawnAnimatedSpriteEvent>,
) {
    for spawn_animated_sprite_event in spawn_animated_sprite_events.read() {
        if let Ok(mut entity) = commands.get_entity(spawn_animated_sprite_event.spawn_sprite.entity)
        {
            let layout = TextureAtlasLayout::from_grid(
                UVec2::new(
                    spawn_animated_sprite_event
                        .spawn_animated_sprite
                        .sprite_tile_size,
                    spawn_animated_sprite_event
                        .spawn_animated_sprite
                        .sprite_tile_size,
                ),
                spawn_animated_sprite_event
                    .spawn_animated_sprite
                    .frame_count as u32,
                1,
                None,
                None,
            );

            let texture_atlas_layout = texture_atlas_layouts.add(layout);

            let texture = asset_server.load(
                spawn_animated_sprite_event
                    .spawn_sprite
                    .sprite_path
                    .to_string(),
            );

            let mut sprite = Sprite::from_atlas_image(
                texture.clone(),
                TextureAtlas {
                    layout: texture_atlas_layout.clone(),
                    index: 0,
                },
            );
            sprite.custom_size = Some(spawn_animated_sprite_event.spawn_sprite.size);

            let animation_timer = AnimationTimer::new(
                spawn_animated_sprite_event
                    .spawn_animated_sprite
                    .frame_timing,
                spawn_animated_sprite_event
                    .spawn_animated_sprite
                    .frame_count,
            );

            entity.insert((
                sprite,
                animation_timer,
                spawn_animated_sprite_event.spawn_sprite.transform,
            ));
        }
    }
}
