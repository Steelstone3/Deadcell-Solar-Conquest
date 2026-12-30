use crate::events::{
    spawn_animated_sprite_event::{SpawnAnimatedSpriteEvent, spawn_animated_sprite_event_handler},
    spawn_sprite_event::{SpawnSpriteEvent, spawn_sprite_event_handler},
};
use bevy::{
    app::Update,
    prelude::{App, Plugin},
};
use deadcell_solar_conquest_shared::messages::spawn_universe_events::{
    SpawnPlanetEvent, SpawnSpaceEvent, SpawnStarEvent,
};

pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<SpawnSpriteEvent>();
        app.add_message::<SpawnAnimatedSpriteEvent>();
        app.add_message::<SpawnSpaceEvent>();
        app.add_message::<SpawnStarEvent>();
        app.add_message::<SpawnPlanetEvent>();
        app.add_systems(Update, spawn_sprite_event_handler);
        app.add_systems(Update, spawn_animated_sprite_event_handler);
        // app.add_message::<SpawnAnimatedSpriteEvent>();
        // app.add_message::<MouseLeftClickEvent>();
        // app.add_message::<MouseLeftClickModifierEvent>();
        // app.add_message::<MouseRightClickEvent>();
        // app.add_message::<SelectionAreaEvent>();
    }
}
