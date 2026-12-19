use crate::{
    models::{context::InputContext, state::State},
    screens::input::get_input_context,
};

mod menu;

fn update(state: &mut State, input_ctx: &InputContext) {
    menu::update_menu(state, &input_ctx);
}

fn draw(state: &State) {
    menu::draw_menu(state);
}

pub fn handle(state: &mut State) {
    let input_ctx = get_input_context();
    update(state, &input_ctx);
    draw(state);
}
