use strum::FromRepr;

use crate::models::{
    entity::EntityEffects,
    vec2f::{Vec2f, Vec2fOp, vec2f},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, FromRepr, Hash)]
#[repr(u32)]
pub enum Boundary {
    Wall = 0,
    Stair = 1,
    StairRight = 2,
    StairLeft = 3,
}

const NULL_EFFECT: EntityEffects = EntityEffects {
    velocity_ops: vec![],
};

const STAIR_SPEED_MULTIPLIER: f32 = 0.6;
const STAIR_SLOPE: f32 = 0.5;

const STAIR_SPEED_REDUCTION: Vec2fOp = |vec| vec * STAIR_SPEED_MULTIPLIER;
const STAIR_RIGHT_VELOCITY_Y: Vec2fOp = |vec| {
    let added_y_vel = if vec.x != 0.0 {
        vec2f(0.0, -vec.x * STAIR_SLOPE)
    } else {
        Vec2f::ZERO
    };
    vec + added_y_vel
};
const STAIR_LEFT_VELOCITY_Y: Vec2fOp = |vec| {
    let added_y_vel = if vec.x != 0.0 {
        vec2f(0.0, vec.x * STAIR_SLOPE)
    } else {
        Vec2f::ZERO
    };
    vec + added_y_vel
};

pub fn get_boundary_effects(boundary: &Boundary) -> EntityEffects {
    match boundary {
        Boundary::Wall => NULL_EFFECT,
        Boundary::Stair => EntityEffects {
            velocity_ops: vec![STAIR_SPEED_REDUCTION],
        },
        Boundary::StairRight => EntityEffects {
            velocity_ops: vec![STAIR_SPEED_REDUCTION, STAIR_RIGHT_VELOCITY_Y],
        },
        Boundary::StairLeft => EntityEffects {
            velocity_ops: vec![STAIR_SPEED_REDUCTION, STAIR_LEFT_VELOCITY_Y],
        },
    }
}
