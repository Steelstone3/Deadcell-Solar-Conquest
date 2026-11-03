use bevy::{
    ecs::{
        message::MessageReader,
        system::{Commands, Res, ResMut},
    },
    math::Vec3,
    transform::components::Transform,
};
use bevy_replicon::shared::replication::Replicated;
use bevy_replicon_renet::{RenetServer, renet::DefaultChannel};
use deadcell_solar_conquest_shared::{
    components::universe::space::Space,
    messages::server_messages::ServerMessages,
    resources::{constants::SPACE_TILE_SIZE, game_settings::GameSettings},
};

use crate::{events::spawn_world_events::SpawnSpaceEvent, resources::universe::Universe};

pub fn spawn_space_on_client_connected(
    mut commands: Commands,
    mut spawn_space_event: MessageReader<SpawnSpaceEvent>,
    game_settings: Res<GameSettings>,
    mut server: ResMut<RenetServer>,
    universe: Res<Universe>,
) {
    for message in spawn_space_event.read() {
        println!("Client entity connected! Generating world...",);

        let client_id = message.client_id;

        let mut space = Space::new(universe.random_space_sprite);

        for x in -game_settings.map_size..game_settings.map_size {
            for y in -game_settings.map_size..game_settings.map_size {
                let transform = Transform {
                    translation: Vec3::new(
                        (x as f32 * SPACE_TILE_SIZE) + (SPACE_TILE_SIZE / 2.0),
                        (y as f32 * SPACE_TILE_SIZE) + (SPACE_TILE_SIZE / 2.0),
                        space.size_component.z_index,
                    ),
                    ..Default::default()
                };

                space.transform = transform;

                commands.spawn((space, space.transform, Replicated));

                // send spawn space server message
                let payload = bincode_next::serde::encode_to_vec(
                    &ServerMessages::OnClientConnectionSpawnSpace { space },
                    bincode_next::config::standard(),
                )
                .unwrap_or_default();

                server.send_message(client_id, DefaultChannel::ReliableOrdered, payload);
            }
        }
    }
}
