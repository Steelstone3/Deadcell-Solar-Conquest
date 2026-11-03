use crate::assets::{enum_random::RandomVariant, sprites::starship_sprites::StarshipSprites};
use bevy::ecs::resource::Resource;
use serde::{Deserialize, Serialize};
use strum::VariantArray;

#[derive(Debug, Resource, Serialize, Deserialize, Clone)]
pub struct PlayerFaction {
    pub faction: Factions,
}

impl Default for PlayerFaction {
    fn default() -> Self {
        Self {
            faction: Factions::random_variant(),
        }
    }
}

#[derive(PartialEq, Default, VariantArray, Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Factions {
    #[default]
    GranokImperialEmpire,
    StarGuardAlliance,
    UniversalMechanicalContingent,
    VoidwalkerCollective,
    None,
}

impl Factions {
    pub fn determine_faction(starship_sprite: StarshipSprites) -> Factions {
        match starship_sprite {
            StarshipSprites::GranokImperialEmpireCorvette => Factions::GranokImperialEmpire,
            StarshipSprites::GranokImperialEmpireDestroyer => Factions::GranokImperialEmpire,
            StarshipSprites::GranokImperialEmpireFighter => Factions::GranokImperialEmpire,
            StarshipSprites::StarGuardAllianceBattleCruiser => Factions::StarGuardAlliance,
            StarshipSprites::StarGuardAllianceBattleship => Factions::StarGuardAlliance,
            StarshipSprites::StarGuardAllianceCorvette => Factions::StarGuardAlliance,
            StarshipSprites::StarGuardAllianceDestroyer => Factions::StarGuardAlliance,
            StarshipSprites::StarGuardAllianceTorpedoShip => Factions::StarGuardAlliance,
            StarshipSprites::UniversalMechanicalContingentDestroyer => {
                Factions::UniversalMechanicalContingent
            }
            StarshipSprites::UniversalMechanicalContingentIntelShip => {
                Factions::UniversalMechanicalContingent
            }
            StarshipSprites::VoidwalkerCollectiveDreadnought => Factions::VoidwalkerCollective,
            StarshipSprites::VoidwalkerCollectiveFighter => Factions::VoidwalkerCollective,
            StarshipSprites::None => Factions::None,
        }
    }
}
