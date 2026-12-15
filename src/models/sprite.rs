use macroquad::experimental::animation::{AnimatedSprite, Animation, AnimationFrame};
use macroquad::prelude::*;
use serde::Deserialize;

use crate::constants::PIXELS_PER_TILE;
use crate::models::entity::{EntityDirection, EntityState};

pub struct Sprite {
    pub texture: Texture2D,
    animation: AnimatedSprite,
    animation_names: Vec<String>,
}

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

        let animation = AnimatedSprite::new(tile_width, tile_height, &animations, true);
        let animation_names = sheet
            .meta
            .frame_tags
            .iter()
            .map(|tag| tag.name.clone())
            .collect();

        Self {
            texture,
            animation,
            animation_names,
        }
    }

    pub fn update_animation(&mut self) {
        self.animation.update();
    }

    fn get_animation_idx(&self, state: EntityState, direction: EntityDirection) -> usize {
        // fallback to a cardinal direction if not found
        let candidates: &[EntityDirection] = match direction {
            EntityDirection::N => &[EntityDirection::N],
            EntityDirection::NE => &[EntityDirection::NE, EntityDirection::E],
            EntityDirection::E => &[EntityDirection::E],
            EntityDirection::SE => &[EntityDirection::SE, EntityDirection::E],
            EntityDirection::S => &[EntityDirection::S],
            EntityDirection::SW => &[EntityDirection::SW, EntityDirection::W],
            EntityDirection::W => &[EntityDirection::W],
            EntityDirection::NW => &[EntityDirection::NW, EntityDirection::W],
        };

        for direction in candidates {
            let name = format!("{state}_{direction}");
            if let Some(idx) = self.animation_names.iter().position(|n| n == &name) {
                return idx;
            }
        }

        // fallback to idle
        for direction in candidates {
            let name = format!("{}_{}", EntityState::Idle, direction);
            if let Some(idx) = self.animation_names.iter().position(|n| n == &name) {
                return idx;
            }
        }

        0
    }

    pub fn set_animation(&mut self, state: EntityState, direction: EntityDirection) {
        self.animation
            .set_animation(self.get_animation_idx(state, direction));
    }

    pub fn frame(&self) -> AnimationFrame {
        self.animation.frame()
    }

    pub fn frame_width(&self) -> f32 {
        self.frame().source_rect.w / PIXELS_PER_TILE
    }

    pub fn frame_height(&self) -> f32 {
        self.frame().source_rect.h / PIXELS_PER_TILE
    }
}
