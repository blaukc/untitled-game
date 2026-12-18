use macroquad::experimental::animation::{AnimatedSprite, Animation, AnimationFrame};
use macroquad::prelude::*;
use serde::Deserialize;

use crate::constants::PIXELS_PER_TILE;
use crate::models::entity::{EntityDirection, EntityState};

#[derive(Deserialize)]
struct AsepriteSheet {
    frames: Vec<FrameData>,
    meta: Meta,
}

#[derive(Deserialize)]
struct FrameData {
    frame: RectData,
    duration: u32,
}

#[derive(Deserialize)]
struct RectData {
    // x: f32,
    // y: f32,
    w: f32,
    h: f32,
}

#[derive(Deserialize)]
struct Meta {
    #[serde(rename = "frameTags", default)]
    frame_tags: Vec<FrameTag>,
}

#[derive(Deserialize)]
struct FrameTag {
    name: String,
    from: usize,
    to: usize,
}
pub struct Sprite {
    pub texture: Texture2D,
    animated_sprite: AnimatedSprite,
    animation_names: Vec<String>,
    animations: Vec<Animation>,
    elapsed: f32,
}

// Animation frames based on dt, if frame duration for an animation is <= 50ms, frames may be skipped because dt is clamped to 0.05.
impl Sprite {
    pub async fn new(name: &str) -> Self {
        let png_path = format!("assets/sprites/{name}/{name}.png");
        let texture = load_texture(&png_path).await.unwrap();
        texture.set_filter(FilterMode::Nearest);

        let json_path = format!("assets/sprites/{name}/{name}.json");
        let json_str = load_string(&json_path).await.unwrap();
        let sheet: AsepriteSheet = serde_json::from_str(&json_str).unwrap();

        let tile_width = sheet.frames[0].frame.w as u32;
        let tile_height = sheet.frames[0].frame.h as u32;

        let animations: Vec<Animation> = sheet
            .meta
            .frame_tags
            .iter()
            .enumerate()
            .map(|(row_idx, tag)| {
                let frame_count = (tag.to - tag.from + 1) as u32;
                let duration_ms = sheet.frames[tag.from].duration.max(1) as f32;
                let fps = (1000.0 / duration_ms).round() as u32;

                Animation {
                    name: tag.name.clone(),
                    row: row_idx as u32,
                    frames: frame_count,
                    fps,
                }
            })
            .collect();

        let animated_sprite = AnimatedSprite::new(tile_width, tile_height, &animations, true);
        let animation_names = sheet
            .meta
            .frame_tags
            .iter()
            .map(|tag| tag.name.clone())
            .collect();

        Self {
            texture,
            animated_sprite,
            animation_names,
            animations,
            elapsed: 0.0,
        }
    }

    fn current_animation_frames(&self) -> u32 {
        self.animations[self.animated_sprite.current_animation()].frames
    }

    fn current_animation_fps(&self) -> u32 {
        self.animations[self.animated_sprite.current_animation()].fps
    }

    fn current_animation_duration(&self) -> u32 {
        self.current_animation_frames() * self.current_animation_fps()
    }

    pub fn is_animation_finished(&self, dt: f32) -> bool {
        self.elapsed + dt > self.current_animation_duration() as f32
    }

    pub fn update_animation(&mut self, state: EntityState, direction: EntityDirection, dt: f32) {
        let idx = self.get_animation_idx(state, direction);
        if idx != self.animated_sprite.current_animation() {
            self.animated_sprite.set_animation(idx);
            self.animated_sprite.set_frame(0);
            self.elapsed = 0.0;
        } else {
            self.elapsed += dt;
            let next_frame = (self.elapsed * self.current_animation_fps() as f32).floor() as u32;
            self.animated_sprite.set_frame(next_frame);

            self.elapsed %= self.current_animation_duration() as f32
        }
    }

    fn get_animation_idx(&self, state: EntityState, direction: EntityDirection) -> usize {
        let name = format!("{state}_{direction}");
        if let Some(idx) = self.animation_names.iter().position(|n| n == &name) {
            return idx;
        }

        // fallback to idle
        let name = format!("{}_{}", EntityState::Idle, direction);
        if let Some(idx) = self.animation_names.iter().position(|n| n == &name) {
            return idx;
        }

        0
    }

    pub fn set_animation(&mut self, state: EntityState, direction: EntityDirection) {
        let idx = self.get_animation_idx(state, direction);
        if idx != self.animated_sprite.current_animation() {
            self.animated_sprite.set_animation(idx);
            self.animated_sprite.set_frame(0);
            self.elapsed = 0.0;
        }
    }

    pub fn frame(&self) -> AnimationFrame {
        self.animated_sprite.frame()
    }

    pub fn frame_width(&self) -> f32 {
        self.frame().source_rect.w / PIXELS_PER_TILE
    }

    pub fn frame_height(&self) -> f32 {
        self.frame().source_rect.h / PIXELS_PER_TILE
    }
}
