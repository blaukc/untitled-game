use macroquad::experimental::animation::{AnimatedSprite, Animation, AnimationFrame};
use macroquad::prelude::*;
use rapier2d::math::Vec2 as RapierVec2;
use rapier2d::prelude::*;
use serde::Deserialize;
use strum::{AsRefStr, Display, EnumString};

use crate::constants::PIXELS_PER_TILE;
use crate::models::vec2f::Vec2f;

// Sprite sizes in tiles.
const SHADOW_RADIUS_X: f32 = 16.0 / PIXELS_PER_TILE;
const SHADOW_RADIUS_Y: f32 = 5.0 / PIXELS_PER_TILE;
const SHADOW_OFFSET_Y: f32 = -3.0 / PIXELS_PER_TILE;

const PLAYER_SPEED: f32 = 10.0;
const PLAYER_SCALE: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, AsRefStr)]
#[strum(serialize_all = "lowercase")]
enum EntityDirection {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, AsRefStr)]
#[strum(serialize_all = "snake_case")]

pub enum EntityState {
    Idle,
    Run,
    Attack,
}

pub struct Player {
    body_handle: Option<RigidBodyHandle>,
    collider_handle: Option<ColliderHandle>,
    sprite: Sprite,
}

impl Player {
    pub async fn new() -> Self {
        Self {
            body_handle: None,
            collider_handle: None,
            sprite: Sprite::new("player").await,
        }
    }

    pub fn set_coords(&mut self, pos: Vec2f, world: &mut PhysicsWorld) {
        let Some(handle) = self.body_handle else {
            return;
        };

        if let Some(body) = world.bodies.get_mut(handle) {
            body.set_translation(pos.to_rapier(), true);
            body.set_linvel(RapierVec2::ZERO, true);
        }
    }

    pub fn coords(&self, world: &PhysicsWorld) -> Vec2f {
        let Some(handle) = self.body_handle else {
            return Vec2f::ZERO;
        };

        let Some(body) = world.bodies.get(handle) else {
            return Vec2f::ZERO;
        };

        let center = body.translation();
        Vec2f::new(center.x, center.y)
    }

    pub fn init_world_physics_at(&mut self, world: &mut PhysicsWorld, pos: Vec2f) {
        let body = RigidBodyBuilder::dynamic()
            .translation(Vec2f::ZERO.to_rapier())
            .lock_rotations()
            .build();
        let body_handle = world.bodies.insert(body);

        let collider = ColliderBuilder::round_cuboid(0.20, 0.12, 0.05)
            .friction(0.0)
            .build();
        let collider_handle =
            world
                .colliders
                .insert_with_parent(collider, body_handle, &mut world.bodies);

        self.body_handle = Some(body_handle);
        self.collider_handle = Some(collider_handle);

        self.set_coords(pos, world);
    }

    fn remove_world_physics(&mut self, world: &mut PhysicsWorld) {
        if let Some(handle) = self.body_handle.take() {
            let _ = world.remove_body(handle);
        } else if let Some(handle) = self.collider_handle.take() {
            let _ = world.remove_collider(handle);
        }

        self.collider_handle = None;
    }

    pub fn transfer_world_physics(
        &mut self,
        current_world: &mut PhysicsWorld,
        next_world: &mut PhysicsWorld,
    ) {
        let pos = self.coords(current_world);

        self.remove_world_physics(current_world);
        self.init_world_physics_at(next_world, pos);
    }

    fn update_sprite_movement(&mut self, dir: Vec2f, moving: bool) {
        if dir.x > 0.0 && dir.y > 0.0 {
            self.sprite.set_direction(EntityDirection::SE);
        } else if dir.x < 0.0 && dir.y > 0.0 {
            self.sprite.set_direction(EntityDirection::SW);
        } else if dir.x > 0.0 && dir.y < 0.0 {
            self.sprite.set_direction(EntityDirection::NE);
        } else if dir.x < 0.0 && dir.y < 0.0 {
            self.sprite.set_direction(EntityDirection::NW);
        } else if dir.x == 0.0 && dir.y < 0.0 {
            self.sprite.set_direction(EntityDirection::N);
        } else if dir.x == 0.0 && dir.y > 0.0 {
            self.sprite.set_direction(EntityDirection::S);
        } else if dir.x > 0.0 && dir.y == 0.0 {
            self.sprite.set_direction(EntityDirection::E);
        } else if dir.x < 0.0 && dir.y == 0.0 {
            self.sprite.set_direction(EntityDirection::W);
        }

        self.sprite.set_animation(if moving {
            EntityState::Run
        } else {
            EntityState::Idle
        });
    }

    fn update_movement(&mut self, world: &mut PhysicsWorld) {
        let Some(handle) = self.body_handle else {
            return;
        };

        let mut dir = Vec2f::ZERO;
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dir.x += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dir.x -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dir.y += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dir.y -= 1.0;
        }
        let moving = dir != Vec2f::ZERO;

        self.update_sprite_movement(dir, moving);

        let vel = if moving {
            dir.to_rapier().normalize() * PLAYER_SPEED
        } else {
            RapierVec2::ZERO
        };
        if let Some(body) = world.bodies.get_mut(handle) {
            body.set_linvel(RapierVec2::new(vel.x, vel.y), true);
        }
    }

    pub fn update(&mut self, world: &mut PhysicsWorld) {
        self.update_movement(world);
        self.sprite.update_animation();
    }

    pub fn draw_at(&self, pos: Vec2f) {
        draw_ellipse(
            pos.x,
            pos.y + SHADOW_OFFSET_Y,
            SHADOW_RADIUS_X,
            SHADOW_RADIUS_Y,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.35),
        );

        let width = self.sprite.frame_width() * PLAYER_SCALE;
        let height = self.sprite.frame_height() * PLAYER_SCALE;

        draw_texture_ex(
            &self.sprite.texture,
            pos.x - width / 2.0,
            pos.y - height,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(width, height)),
                source: Some(self.sprite.frame().source_rect),
                ..Default::default()
            },
        );
    }
}

struct Sprite {
    pub texture: Texture2D,
    pub animation: AnimatedSprite,
    pub direction: EntityDirection,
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
    x: f32,
    y: f32,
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
            direction: EntityDirection::S,
            animation_names,
        }
    }

    pub fn update_animation(&mut self) {
        self.animation.update();
    }

    fn get_animation_idx(&self, state: EntityState) -> usize {
        // fallback to a cardinal direction if not found
        let candidates: &[EntityDirection] = match self.direction {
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

    pub fn set_animation(&mut self, state: EntityState) {
        self.animation.set_animation(self.get_animation_idx(state));
    }

    pub fn set_direction(&mut self, direction: EntityDirection) {
        self.direction = direction;
    }

    fn frame(&self) -> AnimationFrame {
        self.animation.frame()
    }

    pub fn frame_width(&self) -> f32 {
        self.frame().source_rect.w / PIXELS_PER_TILE
    }

    pub fn frame_height(&self) -> f32 {
        self.frame().source_rect.h / PIXELS_PER_TILE
    }
}
