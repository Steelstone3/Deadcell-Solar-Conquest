use crate::resources::universe::Universe;
use bevy::app::Plugin;
use deadcell_solar_conquest_shared::resources::lobby::ServerLobby;

pub struct ResourcesPlugin;

impl Plugin for ResourcesPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.init_resource::<ServerLobby>();
        app.init_resource::<Universe>();
    }
}
