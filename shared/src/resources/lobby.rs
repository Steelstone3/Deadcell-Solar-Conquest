use bevy::ecs::resource::Resource;
use bevy_replicon_renet::renet::ClientId;

#[derive(Debug, Default, Resource)]
pub struct ServerLobby {
    // pub players: HashMap<ClientId, Entity>,
    pub players: Vec<ClientId>,
}
