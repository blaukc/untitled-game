use crate::{
    models::{context::InputContext, state::State},
    screens::input::get_input_context,
};

mod complete_menu;
mod debug_overlay;
mod game;
mod pause_menu;

fn update(state: &mut State, input_ctx: &InputContext) {
    game::update_game(state, &input_ctx);
    pause_menu::update_pause_menu(state, &input_ctx);
    complete_menu::update_complete_menu(state, &input_ctx);
    debug_overlay::update_debug_overlay(state, &input_ctx);
}

fn draw(state: &State) {
    game::draw_game(state);
    pause_menu::draw_pause_menu(state);
    complete_menu::draw_complete_menu(state);
    debug_overlay::draw_debug_overlay(state);
}

pub fn handle(state: &mut State) {
    let input_ctx = get_input_context();
    update(state, &input_ctx);
    draw(state);
}
