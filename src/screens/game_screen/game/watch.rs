use crate::constants::PIXELS_PER_TILE;
use crate::models::entity::HasEntity;
use crate::models::state::GameState;
use crate::models::vec2f::Vec2f;

use macroquad::prelude::*;

pub const WATCH_WIDTH: f32 = 320.0;
const WATCH_FACE_RADIUS: f32 = 120.0;
const WATCH_FACE_DIAMETER: f32 = WATCH_FACE_RADIUS * 2.0;
const WATCH_FACE_MARGIN: f32 = 60.0;
const WATCH_HEADER_SPACE: f32 = 18.0;
const WATCH_FOOTER_SPACE: f32 = 34.0;
const WATCH_BG: Color = Color::new(0.06, 0.07, 0.09, 1.0);
const MAX_TIMELINES: usize = 3;

fn draw_watch_background(watch_panel_x: f32) {
    let panel_height = screen_height();
    draw_rectangle(watch_panel_x, 0.0, WATCH_WIDTH, panel_height, WATCH_BG);
}

fn draw_corner_masks(center_x: f32, center_y: f32) {
    // Cover the four corners of the square face, leaving the circle visible.
    // Each mask stays inside the square, so nothing spills over the panel.
    let radius = WATCH_FACE_RADIUS;
    let segments = 16;
    let corners = [
        ((radius, -radius), -std::f32::consts::FRAC_PI_2, 0.0),
        ((radius, radius), 0.0, std::f32::consts::FRAC_PI_2),
        (
            (-radius, radius),
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
        ),
        (
            (-radius, -radius),
            std::f32::consts::PI,
            1.5 * std::f32::consts::PI,
        ),
    ];

    for ((offset_x, offset_y), start, end) in corners {
        let corner = vec2(center_x + offset_x, center_y + offset_y);
        let mut prev = vec2(
            center_x + radius * start.cos(),
            center_y + radius * start.sin(),
        );

        for i in 1..=segments {
            let angle = start + (end - start) * i as f32 / segments as f32;
            let next = vec2(
                center_x + radius * angle.cos(),
                center_y + radius * angle.sin(),
            );
            draw_triangle(corner, prev, next, WATCH_BG);
            prev = next;
        }
    }
}

fn draw_watch_face(
    game_state: &GameState,
    player_coords: Vec2f,
    name: &str,
    is_current: bool,
    center_x: f32,
    center_y: f32,
) {
    let size = WATCH_FACE_DIAMETER;
    let left = center_x - WATCH_FACE_RADIUS;
    let top = center_y - WATCH_FACE_RADIUS;

    if is_current {
        // Greyed out: this is the timeline we are already in.
        draw_circle(
            center_x,
            center_y,
            WATCH_FACE_RADIUS,
            Color::new(0.18, 0.18, 0.2, 1.0),
        );
        draw_circle_lines(
            center_x,
            center_y,
            WATCH_FACE_RADIUS,
            2.0,
            Color::new(0.4, 0.4, 0.43, 1.0),
        );
        return;
    }

    let camera = Camera2D {
        target: player_coords.to_mq(),
        zoom: vec2(2.0 * PIXELS_PER_TILE / size, 2.0 * PIXELS_PER_TILE / size),
        viewport: Some((
            left as i32,
            (screen_height() - top - size) as i32,
            size as i32,
            size as i32,
        )),
        ..Default::default()
    };

    set_camera(&camera);
    game_state.level.draw_world(name);
    game_state.player.draw_at(player_coords);
    set_default_camera();

    draw_corner_masks(center_x, center_y);
    draw_circle_lines(center_x, center_y, WATCH_FACE_RADIUS, 2.0, GRAY);
}

fn draw_watch_header(name: &str, center_x: f32, center_y: f32) {
    let label = format!("Timeline {name}");
    let color = LIGHTGRAY;
    let text_size = 20;
    let text = measure_text(&label, None, text_size, 1.0);
    draw_text(
        &label,
        center_x - text.width / 2.0,
        center_y - WATCH_FACE_RADIUS - 6.0,
        text_size as f32,
        color,
    );
}

fn draw_watch_footer(center_x: f32, face_bottom: f32, is_active: bool, is_transferrable: bool) {
    let text_size = 16;

    let transfer_label = if is_transferrable {
        "Transferrable: Yes"
    } else {
        "Transferrable: No"
    };
    let transfer_color = if is_transferrable { GREEN } else { RED };
    let transfer_text = measure_text(transfer_label, None, text_size, 1.0);
    draw_text(
        transfer_label,
        center_x - transfer_text.width / 2.0,
        face_bottom + 14.0,
        text_size as f32,
        transfer_color,
    );

    let active_label = if is_active {
        "Active: Yes"
    } else {
        "Active: No"
    };
    let active_color = if is_active { GREEN } else { RED };
    let active_text = measure_text(active_label, None, text_size, 1.0);
    draw_text(
        active_label,
        center_x - active_text.width / 2.0,
        face_bottom + 28.0,
        text_size as f32,
        active_color,
    );
}

pub fn draw_watch(game_state: &GameState) {
    let watch_panel_x = screen_width() - WATCH_WIDTH;
    draw_watch_background(watch_panel_x);

    let count = game_state.world_names.len().min(MAX_TIMELINES);
    let countf = count as f32;
    if count == 0 {
        return;
    }

    let center_x = watch_panel_x + WATCH_WIDTH / 2.0;
    let block_height = WATCH_HEADER_SPACE
        + WATCH_FACE_DIAMETER * countf
        + WATCH_FACE_MARGIN * (countf - 1.0)
        + WATCH_FOOTER_SPACE;
    let block_top = (screen_height() - block_height) / 2.0;
    let first_watch_face_y = block_top + WATCH_HEADER_SPACE + WATCH_FACE_RADIUS;

    let current_world = GameState::get_world(&game_state.worlds, &game_state.current_world_name);
    let player_coords = game_state.player.coords(current_world);

    for i in 0..count {
        let world_name = &game_state.world_names[i];
        let center_y = first_watch_face_y + (WATCH_FACE_DIAMETER + WATCH_FACE_MARGIN) * i as f32;
        let is_current = world_name == &game_state.current_world_name;

        draw_watch_face(
            game_state,
            player_coords,
            world_name,
            is_current,
            center_x,
            center_y,
        );

        draw_watch_header(world_name, center_x, center_y);
        draw_watch_footer(
            center_x,
            center_y + WATCH_FACE_RADIUS,
            is_current,
            game_state.can_change_world(world_name),
        );
    }
}
