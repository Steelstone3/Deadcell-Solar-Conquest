use crate::plugins::{
    events_plugin::EventsPlugin, resources_plugin::ResourcesPlugin, running_plugin::RunningPlugin,
    server_running_plugin::ServerRunningPlugin, server_start_plugin::ServerStartPlugin,
};
use bevy::{
    MinimalPlugins,
    app::{App, PluginGroup, ScheduleRunnerPlugin},
    state::app::StatesPlugin,
};
use bevy_replicon::RepliconPlugins;
use bevy_replicon_renet::{RenetServerPlugin, netcode::NetcodeServerPlugin};
use deadcell_solar_conquest_shared::plugins::glue_plugin::GluePlugin;
use std::time::Duration;

mod events;
mod plugins;
mod resources;
mod systems;

#[deny(clippy::unwrap_used)]
#[deny(clippy::expect_used)]
#[deny(clippy::panic)]
#[deny(unused_must_use)]
fn main() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
            1.0 / 60.0,
        ))),
        StatesPlugin,
        RenetServerPlugin,
        NetcodeServerPlugin,
        RepliconPlugins,
        GluePlugin,
        ServerStartPlugin,
        ServerRunningPlugin,
        EventsPlugin,
        RunningPlugin,
        ResourcesPlugin,
    ));

    app.run();
}
