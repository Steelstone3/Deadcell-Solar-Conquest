use bevy::ecs::{message::MessageWriter, observer::On, system::ResMut};
use bevy_replicon_renet::{
    RenetServer, RenetServerEvent,
    renet::{
        DefaultChannel::{self},
        ServerEvent,
    },
};
use deadcell_solar_conquest_shared::{
    messages::{
        server_messages::ServerMessages,
        spawn_universe_events::{
            SpawnPlanetServerEvent, SpawnSpaceServerEvent, SpawnStarServerEvent,
        },
    },
    resources::lobby::ServerLobby,
};

pub fn send_server_message_system(mut _server: ResMut<RenetServer>) {
    // server.broadcast_message(DefaultChannel::ReliableOrdered, "server message".as_bytes());

    // println!("I am a message being sent from the server to the client");
}

pub fn receive_client_message_system(mut server: ResMut<RenetServer>) {
    for client_id in server.clients_id() {
        while let Some(message_bytes) =
            server.receive_message(client_id, DefaultChannel::ReliableOrdered)
        {
            // Deserialize messages
            match bincode_next::serde::decode_from_slice::<ServerMessages, _>(
                &message_bytes,
                bincode_next::config::standard(),
            ) {
                Ok((message, _)) => match message {
                    #[allow(unused_variables)]
                    ServerMessages::SpawnPlayer { player } => {}
                    #[allow(unused_variables)]
                    ServerMessages::OnClientConnectionSpawnSpace { space } => {}
                    #[allow(unused_variables)]
                    ServerMessages::OnClientConnectionSpawnStar { star } => {}
                    #[allow(unused_variables)]
                    ServerMessages::OnClientConnectionSpawnPlanet { planet } => {}
                    #[allow(unused_variables)]
                    ServerMessages::OnClientConnectionSpawnFleet { faction, starship } => {}
                    #[allow(unused_variables)]
                    ServerMessages::GameplayMoveStarship { starship } => {}
                    #[allow(unused_variables)]
                    ServerMessages::GameplaySpawnStarship { starship } => {}
                    #[allow(unused_variables)]
                    ServerMessages::GameplayDespawnStarship { starship } => {}
                },
                Err(e) => {
                    println!("Failed to deserialize message from client {client_id}: {e}");
                }
            }
        }
    }
}

pub fn handle_events_system(
    server_event: On<RenetServerEvent>,
    mut server_lobby: ResMut<ServerLobby>,
    mut spawn_space_server_event: MessageWriter<SpawnSpaceServerEvent>,
    mut spawn_star_server_event: MessageWriter<SpawnStarServerEvent>,
    mut spawn_planet_server_event: MessageWriter<SpawnPlanetServerEvent>,
) {
    match **server_event {
        ServerEvent::ClientConnected { client_id } => {
            println!("Client {client_id} connected");

            server_lobby.players.push(client_id);

            spawn_space_server_event.write(SpawnSpaceServerEvent { client_id });
            spawn_star_server_event.write(SpawnStarServerEvent { client_id });
            spawn_planet_server_event.write(SpawnPlanetServerEvent { client_id });
        }
        ServerEvent::ClientDisconnected { client_id, reason } => {
            println!("Client {client_id} disconnected: {reason}");
        }
    }
}
