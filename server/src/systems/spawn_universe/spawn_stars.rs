use bevy::{
    ecs::{
        message::MessageReader,
        system::{Commands, ResMut},
    },
    math::Vec3,
    prelude::Res,
    transform::components::Transform,
};
use bevy_replicon::shared::replication::Replicated;
use bevy_replicon_renet::{RenetServer, renet::DefaultChannel};
use deadcell_solar_conquest_shared::{
    assets::{enum_random::RandomVariant, sprites::star_sprites::StarSprites},
    components::universe::star::Star,
    messages::{server_messages::ServerMessages, spawn_universe_events::SpawnStarServerEvent},
    resources::constants::{MAP_SIZE, MAX_STAR_COUNT, SPACE_TILE_SIZE},
};
use rand::RngExt;

use crate::resources::universe::Universe;

// TODO better spacing
// TODO better distribution across the map (maybe spawn zones)
pub fn spawn_stars_on_client_connected(
    mut commands: Commands,
    mut spawn_star_server_event: MessageReader<SpawnStarServerEvent>,
    mut server: ResMut<RenetServer>,
    universe: Res<Universe>,
) {
    for message in spawn_star_server_event.read() {
        for star in universe.random_stars.clone() {
            println!("Client entity connected! Generating stars...",);
            commands.spawn((star, star.transform, Replicated));

            // send spawn space server message
            let payload = bincode_next::serde::encode_to_vec(
                &ServerMessages::OnClientConnectionSpawnStar { star },
                bincode_next::config::standard(),
            )
            .unwrap_or_default();

            server.send_message(message.client_id, DefaultChannel::ReliableOrdered, payload);
        }
    }
}

pub fn random_star_distribution() -> Vec<Star> {
    let mut stars = Vec::<Star>::new();

    let mut rng = rand::rng();
    let star_count = rng.random_range(1..=MAX_STAR_COUNT);

    for _ in 0..star_count {
        let mut star = Star::new(StarSprites::random_variant());

        let x: f32 = rng.random_range(
            -SPACE_TILE_SIZE * ((MAP_SIZE - 1) as f32)..SPACE_TILE_SIZE * ((MAP_SIZE - 1) as f32),
        );
        let y: f32 = rng.random_range(
            -SPACE_TILE_SIZE * ((MAP_SIZE - 1) as f32)..SPACE_TILE_SIZE * ((MAP_SIZE - 1) as f32),
        );

        star.transform = Transform {
            translation: Vec3::new(x, y, star.size_component.z_index),
            ..Default::default()
        };

        stars.push(star);
    }

    stars
}
