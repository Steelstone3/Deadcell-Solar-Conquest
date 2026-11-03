use bevy::ecs::resource::Resource;

#[derive(Resource)]
pub struct GameSettings {
    pub map_size: i32,
    pub lobby: Vec<u64>,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            map_size: 32,
            lobby: Vec::new(),
        }
    }
}
