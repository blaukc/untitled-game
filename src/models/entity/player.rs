use macroquad::prelude::*;
use rapier2d::pipeline::PhysicsWorld;

use crate::constants::PIXELS_PER_TILE;
use crate::models::context::InputContext;
use crate::models::entity::{Entity, EntityDirection, EntityState, HasEntity};
use crate::models::level::Boundary;
use crate::models::sprite::Sprite;
use crate::models::vec2f::Vec2f;

// Sprite sizes in tiles.
const SHADOW_RADIUS_X: f32 = 18.0 / PIXELS_PER_TILE;
const SHADOW_RADIUS_Y: f32 = 7.0 / PIXELS_PER_TILE;
const SHADOW_OFFSET_Y: f32 = -3.0 / PIXELS_PER_TILE;

const PLAYER_SPEED: f32 = 10.0;
const ATTACK_DASH_SPEED: f32 = 20.0;
const PLAYER_SCALE: f32 = 0.5;

const STAIR_SPEED_MULTIPLIER: f32 = 0.6;
const STAIR_SLOPE: f32 = 0.5;

pub struct Player {
    entity: Entity,

    sprite: Sprite,
    direction: EntityDirection,
    state: EntityState,

    action_angle: Vec2f,
}

impl HasEntity for Player {
    fn entity(&self) -> &Entity {
        &self.entity
    }

    fn entity_mut(&mut self) -> &mut Entity {
        &mut self.entity
    }
}

impl Player {
    pub async fn new() -> Self {
        Self {
            entity: Entity::new(),
            sprite: Sprite::new("player").await,
            direction: EntityDirection::S,
            state: EntityState::Idle,
            action_angle: Vec2f::ZERO,
        }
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

    pub fn current_boundary(&self, world: &PhysicsWorld) -> Option<Boundary> {
        self.get_intersecting_colliders(world)
            .find_map(|other_collider| {
                if !other_collider.is_sensor() {
                    return None;
                }

                Boundary::from_repr(other_collider.user_data as u32)
            })
    }

    pub fn apply_boundary_effect(&mut self, world: &mut PhysicsWorld, boundary: Boundary) {
        let mut vel = self.get_velocity(world);

        match boundary {
            Boundary::Stair => {
                vel = vel * STAIR_SPEED_MULTIPLIER;
            }
            Boundary::StairRight => {
                vel = vel * STAIR_SPEED_MULTIPLIER;
                if vel.x != 0.0 {
                    vel.y = -vel.x * STAIR_SLOPE;
                }
            }
            Boundary::StairLeft => {
                vel = vel * STAIR_SPEED_MULTIPLIER;
                if vel.x != 0.0 {
                    vel.y = vel.x * STAIR_SLOPE;
                }
            }
            Boundary::Wall => {}
        }

        self.set_velocity(world, vel);
    }

    fn handle_idle(&mut self, world: &mut PhysicsWorld) {
        self.set_velocity(world, Vec2f::ZERO);
    }

    fn update_sprite_direction(&mut self, dir: Vec2f) {
        if dir.x > 0.0 {
            self.direction = EntityDirection::E;
        } else if dir.x < 0.0 {
            self.direction = EntityDirection::W;
        } else if dir.y < 0.0 {
            self.direction = EntityDirection::N;
        } else if dir.y > 0.0 {
            self.direction = EntityDirection::S;
        }
    }

    fn handle_movement(&mut self, world: &mut PhysicsWorld, direction: Vec2f, speed: f32) {
        self.update_sprite_direction(direction);
        self.set_velocity(world, direction.normalize_or_zero() * speed);
    }

    fn handle_attack(&mut self, attack_angle: Option<f32>, world: &mut PhysicsWorld) {
        if let Some(angle) = attack_angle {
            let direction = Vec2f::new(angle.cos(), angle.sin());
            self.action_angle = direction;
            self.update_sprite_direction(direction);
        }

        match self.sprite.get_current_frame() {
            0..2 => self.handle_movement(world, self.action_angle, PLAYER_SPEED),
            2 => self.handle_movement(world, self.action_angle, ATTACK_DASH_SPEED),
            _ => self.handle_idle(world),
        }
    }

    pub fn update(&mut self, input_ctx: &InputContext, world: &mut PhysicsWorld) {
        // Player state machine
        let next_state = if input_ctx.player_attack_angle.is_some() {
            EntityState::Basic
        } else if input_ctx.player_move_unit_vector != Vec2f::ZERO {
            EntityState::Run
        } else {
            EntityState::Idle
        };

        // Update state
        self.state = match self.state {
            EntityState::Idle | EntityState::Run => next_state,
            EntityState::Basic => {
                if self.sprite.is_animation_finished(input_ctx.dt) {
                    next_state
                } else {
                    EntityState::Basic
                }
            }
        };

        // Perform current actions
        match self.state {
            EntityState::Idle => self.handle_idle(world),
            EntityState::Run => {
                self.handle_movement(world, input_ctx.player_move_unit_vector, PLAYER_SPEED)
            }
            EntityState::Basic => self.handle_attack(input_ctx.player_attack_angle, world),
        }

        self.sprite
            .update_animation(self.state, self.direction, input_ctx.dt);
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
