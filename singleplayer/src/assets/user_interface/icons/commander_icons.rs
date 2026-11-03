use bevy::reflect::Reflect;
use std::fmt::Display;
use strum::VariantArray;

// TODO create alternative assets by hand
#[derive(VariantArray, Debug, PartialEq, Reflect, Clone, Copy)]
pub enum CommanderIcon {
    GranokImperialEmpireCommander,
    StarGuardAllianceCommander,
    UniversalMechanicalContigentCommander,
    VoidwalkerCollectiveCommander,
    None,
}

impl Display for CommanderIcon {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommanderIcon::None => {
                write!(formatter, "")
            }
            CommanderIcon::GranokImperialEmpireCommander => write!(
                formatter,
                "images/factions/granok_imperial_empire/granok_imperial_empire_commander.jpg"
            ),
            CommanderIcon::StarGuardAllianceCommander => write!(
                formatter,
                "images/factions/star_guard_alliance/star_guard_alliance_commander.jpg"
            ),
            CommanderIcon::UniversalMechanicalContigentCommander => write!(
                formatter,
                "images/factions/universal_mechanical_contingent/universal_mechanical_contingent_commander.jpg"
            ),
            CommanderIcon::VoidwalkerCollectiveCommander => write!(
                formatter,
                "images/factions/voidwalker_collective/voidwalker_collective_commander.jpg"
            ),
        }
    }
}
