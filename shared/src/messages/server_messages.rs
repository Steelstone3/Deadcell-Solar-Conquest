use crate::{
    components::{
        faction::starship::Starship,
        universe::{planet::Planet, space::Space, star::Star},
    },
    resources::{factions::Factions, player::Player},
};
use bevy::ecs::component::Component;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Component)]
pub enum ServerMessages {
    OnClientConnectionSpawnSpace {
        space: Space,
    },
    OnClientConnectionSpawnStar {
        star: Star,
    },
    OnClientConnectionSpawnPlanet {
        planet: Planet,
    },
    OnClientConnectionSpawnFleet {
        faction: Factions,
        starship: Starship,
    },
    GameplayMoveStarship {
        starship: Starship,
    },
    GameplaySpawnStarship {
        starship: Starship,
    },
    GameplayDespawnStarship {
        starship: Starship,
    },
    SpawnPlayer {
        player: Player,
    },
}
