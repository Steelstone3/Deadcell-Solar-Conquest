use core::fmt::Display;
use rand::{
    Rng, RngExt,
    distr::{Distribution, StandardUniform},
};
use strum::VariantArray;

#[derive(Default, VariantArray)]
pub enum MusicSound {
    #[default]
    MenuMusic,
    CreditMusic,
    Background1,
    Background2,
    Background3,
    Background4,
    Background5,
    AtarkCombat,
    KarcanCombat,
    NoozlerCombat,
}

impl Display for MusicSound {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MusicSound::MenuMusic => {
                write!(formatter, "sounds/music/menu/menu.ogg")
            }
            MusicSound::CreditMusic => {
                write!(formatter, "sounds/music/menu/credits.ogg")
            }
            MusicSound::Background1 => {
                write!(formatter, "sounds/music/background/background_1.ogg")
            }
            MusicSound::Background2 => {
                write!(formatter, "sounds/music/background/background_2.ogg")
            }
            MusicSound::Background3 => {
                write!(formatter, "sounds/music/background/background_3.ogg")
            }
            MusicSound::Background4 => {
                write!(formatter, "sounds/music/background/background_4.ogg")
            }
            MusicSound::Background5 => {
                write!(formatter, "sounds/music/background/background_5.ogg")
            }
            MusicSound::AtarkCombat => {
                write!(formatter, "sounds/music/combat/atark_combat.ogg")
            }
            MusicSound::KarcanCombat => {
                write!(formatter, "sounds/music/combat/karcan_combat.ogg")
            }
            MusicSound::NoozlerCombat => {
                write!(formatter, "sounds/music/combat/noozler_combat.ogg")
            }
        }
    }
}

impl Distribution<MusicSound> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> MusicSound {
        match rng.random_range(0..MusicSound::VARIANTS.len()) {
            1 => MusicSound::MenuMusic,
            2 => MusicSound::CreditMusic,
            3 => MusicSound::Background1,
            4 => MusicSound::Background2,
            5 => MusicSound::Background3,
            6 => MusicSound::Background4,
            7 => MusicSound::Background5,
            8 => MusicSound::AtarkCombat,
            9 => MusicSound::KarcanCombat,
            _ => MusicSound::NoozlerCombat,
        }
    }
}
