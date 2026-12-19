use rapier2d::math::Vec2 as RapierVec2;
use rapier2d::prelude::*;

pub mod enemy;
pub mod player;

use strum::{AsRefStr, Display, EnumString};

use crate::models::{
    entity::enemy::Enemy,
    level::boundary::Boundary,
    vec2f::{Vec2f, Vec2fOp},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, AsRefStr)]
#[strum(serialize_all = "lowercase")]
pub enum EntityDirection {
    N,
    E,
    S,
    W,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, AsRefStr)]
#[strum(serialize_all = "snake_case")]
pub enum EntityState {
    Idle,
    Run,
    Basic,
}

pub struct EntityEffects {
    pub velocity_ops: Vec<Vec2fOp>,
}

pub struct Entity {
    body_handle: Option<RigidBodyHandle>,
    collider_handle: Option<ColliderHandle>,
}

impl Entity {
    pub fn new() -> Self {
        Self {
            body_handle: None,
            collider_handle: None,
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

    pub fn remove_world_physics(&mut self, world: &mut PhysicsWorld) {
        if let Some(handle) = self.body_handle.take() {
            let _ = world.remove_body(handle);
        } else if let Some(handle) = self.collider_handle.take() {
            let _ = world.remove_collider(handle);
        }

        self.collider_handle = None;
    }

    pub fn get_velocity(&self, world: &mut PhysicsWorld) -> Vec2f {
        let Some(handle) = self.body_handle else {
            return Vec2f::ZERO;
        };
        let Some(body) = world.bodies.get(handle) else {
            return Vec2f::ZERO;
        };

        Vec2f::from_rapier(body.linvel())
    }

    pub fn set_velocity(&mut self, world: &mut PhysicsWorld, vel: Vec2f) {
        let Some(handle) = self.body_handle else {
            return;
        };

        if let Some(body) = world.bodies.get_mut(handle) {
            body.set_linvel(RapierVec2::new(vel.x, vel.y), true);
        }
    }

    fn get_intersecting_colliders<'a>(
        &self,
        world: &'a PhysicsWorld,
    ) -> impl Iterator<Item = &'a Collider> + 'a {
        self.collider_handle
            .map(|collider_handle| {
                world.intersection_pairs_with(collider_handle).filter_map(
                    move |(h1, c1, _, c2, intersecting)| {
                        if !intersecting {
                            return None;
                        }

                        Some(if h1 == collider_handle { c2 } else { c1 })
                    },
                )
            })
            .into_iter()
            .flatten()
    }

    pub fn get_current_boundary(&self, world: &PhysicsWorld) -> Option<Boundary> {
        self.get_intersecting_colliders(world)
            .find_map(|other_collider| {
                if !other_collider.is_sensor() {
                    return None;
                }

                Boundary::from_repr(other_collider.user_data as u32)
            })
    }

    pub fn apply_entity_effects(&mut self, effects: &EntityEffects, world: &mut PhysicsWorld) {
        let mut vel = self.get_velocity(world);

        for velocity_op in &effects.velocity_ops {
            vel = velocity_op(vel);
        }

        self.set_velocity(world, vel);
    }
}

pub trait HasEntity {
    fn entity(&self) -> &Entity;
    fn entity_mut(&mut self) -> &mut Entity;

    fn set_coords(&mut self, pos: Vec2f, world: &mut PhysicsWorld) {
        self.entity_mut().set_coords(pos, world);
    }

    fn coords(&self, world: &PhysicsWorld) -> Vec2f {
        self.entity().coords(world)
    }

    fn init_world_physics_at(&mut self, world: &mut PhysicsWorld, pos: Vec2f) {
        self.entity_mut().init_world_physics_at(world, pos);
    }

    fn remove_world_physics(&mut self, world: &mut PhysicsWorld) {
        self.entity_mut().remove_world_physics(world);
    }

    fn get_velocity(&self, world: &mut PhysicsWorld) -> Vec2f {
        self.entity().get_velocity(world)
    }

    fn set_velocity(&mut self, world: &mut PhysicsWorld, vel: Vec2f) {
        self.entity_mut().set_velocity(world, vel);
    }

    fn get_current_boundary(&self, world: &PhysicsWorld) -> Option<Boundary> {
        self.entity().get_current_boundary(world)
    }

    fn apply_entity_effects(&mut self, effects: &EntityEffects, world: &mut PhysicsWorld) {
        self.entity_mut().apply_entity_effects(effects, world);
    }
}

pub enum Npc {
    Enemy(Enemy),
}
