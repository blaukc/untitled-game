use crate::models::vec2f::Vec2f;

pub struct InputContext {
    pub dt: f32,

    pub player_move_unit_vector: Vec2f,
    pub player_attack_angle: Option<f32>,

    pub is_space_pressed: bool,
    pub is_esc_pressed: bool,
    pub is_f3_pressed: bool,
}
