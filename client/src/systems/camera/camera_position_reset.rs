use bevy::{
    ecs::system::{Query, ResMut},
    input::{ButtonInput, keyboard::KeyCode},
    math::Vec3,
};

use crate::systems::queries::camera_queries::MutableCameraTransformQuery;

pub fn camera_position_reset(
    mut input: ResMut<ButtonInput<KeyCode>>,
    mut cameras: Query<MutableCameraTransformQuery>,
) {
    let Ok(mut camera) = cameras.single_mut() else {
        return;
    };

    let is_reset_camera_position_pressed =
        input.clear_just_pressed(KeyCode::Home) || input.clear_just_pressed(KeyCode::KeyC);

    if is_reset_camera_position_pressed {
        let mut translation = camera.transform.translation;
        translation = Vec3::new(0.0, 0.0, translation.z);

        camera.transform.translation = translation;
    }
}
