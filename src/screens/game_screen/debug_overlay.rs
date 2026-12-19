use crate::models::{
    context::InputContext,
    entity::HasEntity,
    state::{GameState, State},
};

use macroquad::prelude::*;

fn toggle_debug_overlay(game_state: &mut GameState, input_ctx: &InputContext) {
    if input_ctx.is_f3_pressed {
        game_state.show_debug = !game_state.show_debug;
    }
}

pub fn update_debug_overlay(state: &mut State, input_ctx: &InputContext) {
    let game_state = &mut state.game;
    toggle_debug_overlay(game_state, &input_ctx);
}

pub fn draw_debug_overlay(state: &State) {
    let game_state = &state.game;
    if !game_state.show_debug {
        return;
    }

    let world = GameState::get_world(&game_state.worlds, &game_state.current_world_name);
    let coords = game_state.player.coords(world);

    let text = format!("player: ({:.2}, {:.2})", coords.x, coords.y);
    let text_size = 20;
    let text_box = measure_text(&text, None, text_size, 1.0);

    draw_rectangle(
        8.0,
        8.0,
        text_box.width + 12.0,
        text_size as f32 + 12.0,
        Color::new(0.0, 0.0, 0.0, 0.6),
    );
    draw_text(
        &text,
        14.0,
        8.0 + text_size as f32 + 2.0,
        text_size as f32,
        WHITE,
    );
}
