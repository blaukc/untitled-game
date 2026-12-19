use macroquad::prelude::*;

use crate::models::{
    context::InputContext,
    state::{GameStatus, Screen, State},
};

mod buttons;

pub fn update_complete_menu(state: &mut State, input_ctx: &InputContext) {
    if state.game.status != GameStatus::Completed {
        return;
    }

    if buttons::main_menu_button().clicked() || input_ctx.is_esc_pressed {
        state.game.reset();
        state.screen = Screen::Menu;
    } else if buttons::next_level_button().clicked() || input_ctx.is_space_pressed {
        state.game.next_level();
    }
}

pub fn draw_complete_menu(state: &State) {
    if state.game.status != GameStatus::Completed {
        return;
    }

    buttons::draw_complete_menu();
}
