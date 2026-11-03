use crate::events::spawn_world_events::{SpawnPlanetEvent, SpawnSpaceEvent, SpawnStarEvent};
use bevy::ecs::{message::MessageWriter, system::ResMut};
use bevy_replicon_renet::{RenetClient, renet::DefaultChannel};
use deadcell_solar_conquest_shared::messages::server_messages::ServerMessages;

pub fn send_client_message_system(mut _client: ResMut<RenetClient>) {
    if !_client.is_connected() {
        // println!("Client disconnected");
    }

    // let message = "client message";
    // client.send_message(DefaultChannel::ReliableOrdered, message.as_bytes().to_vec());

    // println!("I am a message being sent from the client to the server");
}

pub fn receive_server_message_system(
    mut client: ResMut<RenetClient>,
    mut spawn_space_message_writer: MessageWriter<SpawnSpaceEvent>,
    mut spawn_star_message_writer: MessageWriter<SpawnStarEvent>,
    mut spawn_planet_message_writer: MessageWriter<SpawnPlanetEvent>,
) {
    if !client.is_connected() {
        // println!("Client disconnected");
        return;
    }

    while let Some(message_bytes) = client.receive_message(DefaultChannel::ReliableOrdered) {
        match bincode_next::serde::decode_from_slice::<ServerMessages, _>(
            &message_bytes,
            bincode_next::config::standard(),
        ) {
            Ok(message) => match message.0 {
                ServerMessages::OnClientConnectionSpawnSpace { space } => {
                    println!("Spawn space message recieved");
                    spawn_space_message_writer.write(SpawnSpaceEvent { space });
                }
                ServerMessages::OnClientConnectionSpawnStar { star } => {
                    println!("Spawn star message recieved");
                    spawn_star_message_writer.write(SpawnStarEvent { star });
                }
                ServerMessages::OnClientConnectionSpawnPlanet { planet } => {
                    println!("Spawn planet message recieved");
                    spawn_planet_message_writer.write(SpawnPlanetEvent { planet });
                }
                #[allow(unused_variables)]
                ServerMessages::OnClientConnectionSpawnFleet { faction, starship } => {}
                #[allow(unused_variables)]
                ServerMessages::GameplayMoveStarship { starship } => {}
                #[allow(unused_variables)]
                ServerMessages::GameplaySpawnStarship { starship } => {}
                #[allow(unused_variables)]
                ServerMessages::GameplayDespawnStarship { starship } => {}
                #[allow(unused_variables)]
                ServerMessages::SpawnPlayer { player } => {}
            },
            Err(err) => println!(
                "Failed to deserialize: {err:?} len={} bytes={:?}",
                message_bytes.len(),
                &message_bytes[..message_bytes.len().min(32)]
            ),
        }
    }
}
