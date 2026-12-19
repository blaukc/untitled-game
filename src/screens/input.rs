use macroquad::prelude::*;

use crate::models::{context::InputContext, vec2f::Vec2f};

pub fn get_input_context() -> InputContext {
    let mut player_move_unit_vector = Vec2f::ZERO;
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        player_move_unit_vector.x += 1.0;
    }
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        player_move_unit_vector.x -= 1.0;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        player_move_unit_vector.y += 1.0;
    }
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        player_move_unit_vector.y -= 1.0;
    }

    let mut player_attack_angle = None;
    if is_mouse_button_pressed(MouseButton::Left) {
        let mouse = mouse_position_local();
        player_attack_angle = Some(mouse.y.atan2(mouse.x));
    }

    InputContext {
        dt: get_frame_time().min(0.05),
        player_move_unit_vector,
        player_attack_angle,
        is_space_pressed: is_key_pressed(KeyCode::Space),
        is_esc_pressed: is_key_pressed(KeyCode::Escape),
        is_f3_pressed: is_key_pressed(KeyCode::F3),
    }
}
