use crate::components::universe::{planet::Planet, space::Space, star::Star};
use bevy::prelude::*;
use bevy_replicon::prelude::*;

pub struct GluePlugin;

impl Plugin for GluePlugin {
    fn build(&self, app: &mut App) {
        app.replicate::<Space>();
        app.replicate::<Star>();
        app.replicate::<Planet>();
        app.replicate::<Transform>();
    }
}
