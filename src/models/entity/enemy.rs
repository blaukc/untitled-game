use macroquad::prelude::*;
use rapier2d::math::Vec2 as RapierVec2;
use rapier2d::prelude::*;

use crate::models::{
    entity::{Entity, EntityDirection, EntityState, HasEntity},
    vec2f::Vec2f,
};

pub struct Enemy {
    entity: Entity,

    // sprite: Sprite,
    direction: EntityDirection,
    state: EntityState,

    action_angle: Vec2f,
}

impl HasEntity for Enemy {
    fn entity(&self) -> &Entity {
        &self.entity
    }

    fn entity_mut(&mut self) -> &mut Entity {
        &mut self.entity
    }
}

impl Enemy {
    pub async fn new() -> Self {
        Self {
            entity: Entity::new(),
            // sprite: Sprite::new("enemy").await,
            direction: EntityDirection::S,
            state: EntityState::Idle,
            action_angle: Vec2f::ZERO,
        }
    }

    pub fn update() {}

    pub fn draw() {}
}
