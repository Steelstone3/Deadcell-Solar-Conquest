use crate::resources::universe::Universe;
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
    assets::{enum_random::RandomVariant, sprites::space_sprites::SpaceSprites},
    components::universe::space::Space,
    messages::{server_messages::ServerMessages, spawn_universe_events::SpawnSpaceServerEvent},
    resources::constants::{MAP_SIZE, SPACE_TILE_SIZE},
};

pub fn spawn_space_on_client_connected(
    mut commands: Commands,
    mut spawn_space_server_event: MessageReader<SpawnSpaceServerEvent>,
    mut server: ResMut<RenetServer>,
    universe: Res<Universe>,
) {
    for message in spawn_space_server_event.read() {
        println!("Client entity connected! Generating space...",);

        let client_id = message.client_id;

        for space in universe.solar_system.clone() {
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

pub fn create_solar_system() -> Vec<Space> {
    let mut solar_system = Vec::<Space>::new();
    let space_sprite = SpaceSprites::random_variant();

    for x in -MAP_SIZE..MAP_SIZE {
        for y in -MAP_SIZE..MAP_SIZE {
            let mut space = Space::new(space_sprite);

            let transform = Transform {
                translation: Vec3::new(
                    (x as f32 * SPACE_TILE_SIZE) + (SPACE_TILE_SIZE / 2.0),
                    (y as f32 * SPACE_TILE_SIZE) + (SPACE_TILE_SIZE / 2.0),
                    space.size_component.z_index,
                ),
                ..Default::default()
            };

            space.transform = transform;

            solar_system.push(space);
        }
    }

    solar_system
}
