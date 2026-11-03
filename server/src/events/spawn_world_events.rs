use bevy::ecs::message::Message;

#[derive(Message)]
pub struct SpawnSpaceEvent {
    pub client_id: u64,
}
