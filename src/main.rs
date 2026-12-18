use macroquad::prelude::*;

use crate::constants::{SCREEN_HEIGHT, SCREEN_WIDTH};

mod constants;
mod models;
mod screens;

fn window_conf() -> Conf {
    Conf {
        window_title: "Untitled Game".to_owned(),
        window_width: SCREEN_WIDTH as i32,
        window_height: SCREEN_HEIGHT as i32,
        window_resizable: true,
        fullscreen: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game_state = models::state::State::new().await;

    loop {
        match game_state.screen {
            models::state::Screen::Menu => {
                screens::menu_screen::handle(&mut game_state);
            }
            models::state::Screen::Game => {
                screens::game_screen::handle(&mut game_state);
            }
        }

        next_frame().await
    }
}
