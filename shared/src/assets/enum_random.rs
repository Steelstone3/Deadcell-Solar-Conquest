use rand::seq::IndexedRandom;
use strum::VariantArray;

pub trait RandomVariant: VariantArray + Copy + Default {
    fn random_variant() -> Self {
        let mut rng = rand::rng();
        Self::VARIANTS.choose(&mut rng).copied().unwrap_or_default()
    }
}

impl<T: VariantArray + Copy + Default> RandomVariant for T {}
