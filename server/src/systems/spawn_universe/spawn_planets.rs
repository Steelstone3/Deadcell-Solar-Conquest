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
    assets::{enum_random::RandomVariant, sprites::planet_sprites::PlanetSprites},
    components::universe::planet::Planet,
    messages::{server_messages::ServerMessages, spawn_universe_events::SpawnPlanetServerEvent},
    resources::constants::{MAP_SIZE, MAX_PLANET_COUNT, SPACE_TILE_SIZE},
};
use rand::RngExt;

use crate::resources::universe::Universe;

pub fn spawn_planets_on_client_connected(
    mut commands: Commands,
    mut spawn_planet_server_event: MessageReader<SpawnPlanetServerEvent>,
    mut server: ResMut<RenetServer>,
    universe: Res<Universe>,
) {
    for message in spawn_planet_server_event.read() {
        for planet in universe.random_planets.clone() {
            println!("Client entity connected! Generating stars...",);
            commands.spawn((planet, planet.transform, Replicated));

            // send spawn space server message
            let payload = bincode_next::serde::encode_to_vec(
                &ServerMessages::OnClientConnectionSpawnPlanet { planet },
                bincode_next::config::standard(),
            )
            .unwrap_or_default();

            server.send_message(message.client_id, DefaultChannel::ReliableOrdered, payload);
        }
    }
}

pub fn random_planet_distribution() -> Vec<Planet> {
    let mut planets = Vec::<Planet>::new();

    let mut rng = rand::rng();
    let planet_count = rng.random_range(1..=MAX_PLANET_COUNT);

    for _ in 0..planet_count {
        let mut planet = Planet::new(PlanetSprites::random_variant());

        let x: f32 = rng.random_range(
            -SPACE_TILE_SIZE * ((MAP_SIZE - 1) as f32)..SPACE_TILE_SIZE * ((MAP_SIZE - 1) as f32),
        );
        let y: f32 = rng.random_range(
            -SPACE_TILE_SIZE * ((MAP_SIZE - 1) as f32)..SPACE_TILE_SIZE * ((MAP_SIZE - 1) as f32),
        );

        planet.transform = Transform {
            translation: Vec3::new(x, y, planet.size_component.z_index),
            ..Default::default()
        };

        planets.push(planet);
    }

    planets
}
