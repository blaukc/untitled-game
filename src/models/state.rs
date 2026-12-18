use std::collections::HashMap;

use macroquad::prelude::*;
use rapier2d::pipeline::PhysicsWorld;

use crate::constants::END_TOLERANCE;
use crate::models::context::InputContext;
use crate::models::entity::*;
use crate::models::level::*;

pub enum Screen {
    Menu,
    Game,
}

pub struct State {
    pub screen: Screen,
    pub game: GameState,
}

impl State {
    pub async fn new() -> Self {
        Self {
            screen: Screen::Menu,
            game: GameState::new().await,
        }
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum GameStatus {
    Playing,
    Paused,
    Completed,
}

pub struct GameState {
    pub level: Level,
    pub status: GameStatus,
    pub player: Player,
    pub worlds: HashMap<String, PhysicsWorld>,
    pub world_names: Vec<String>,
    pub current_world_name: String,

    pub show_debug: bool,
    pub show_watch: bool,
}

impl GameState {
    pub async fn new() -> Self {
        let level = Level::new("0").await;
        let (current_world_name, _) = level.get_start_coords();

        let mut state = Self {
            level,
            status: GameStatus::Playing,
            player: Player::new().await,
            worlds: HashMap::new(),
            world_names: Vec::new(),
            current_world_name,
            show_debug: false,
            show_watch: false,
        };
        state.reset_world();
        state
    }

    pub fn get_world<'a>(
        worlds: &'a HashMap<String, PhysicsWorld>,
        world_name: &str,
    ) -> &'a PhysicsWorld {
        worlds
            .get(world_name)
            .unwrap_or_else(|| panic!("World {world_name} not found."))
    }

    fn get_world_mut<'a>(
        worlds: &'a mut HashMap<String, PhysicsWorld>,
        world_name: &str,
    ) -> &'a mut PhysicsWorld {
        worlds
            .get_mut(world_name)
            .unwrap_or_else(|| panic!("World {world_name} not found."))
    }

    fn step_physics(&mut self, input_ctx: InputContext, dt: f32) {
        let mut world = Self::get_world_mut(&mut self.worlds, &self.current_world_name);
        world.integration_parameters.dt = dt;

        self.player.update(input_ctx, &mut world);

        if let Some(boundary) = self.player.current_boundary(world) {
            self.player.apply_boundary_effect(world, boundary);
        }

        world.step();
    }

    pub fn can_change_world(&self, world_name: &str) -> bool {
        if world_name == self.current_world_name {
            return false;
        }

        let world = Self::get_world(&self.worlds, &self.current_world_name);
        !self
            .level
            .is_coord_wall(world_name, self.player.coords(world))
    }

    fn change_world(&mut self) {
        let next_index = if is_key_pressed(KeyCode::Key1) {
            0
        } else if is_key_pressed(KeyCode::Key2) {
            1
        } else if is_key_pressed(KeyCode::Key3) {
            2
        } else {
            return;
        };

        let Some(next_world_name) = self.world_names.get(next_index).cloned() else {
            return;
        };

        if next_world_name == self.current_world_name || !self.can_change_world(&next_world_name) {
            return;
        }

        let [Some(current_world), Some(next_world)] = self
            .worlds
            .get_disjoint_mut([&self.current_world_name, &next_world_name])
        else {
            return;
        };

        self.player
            .transfer_world_physics(current_world, next_world);
        self.current_world_name = next_world_name;
    }

    fn check_end_transition(&mut self) {
        let world = Self::get_world_mut(&mut self.worlds, &self.current_world_name);
        let (end_world_name, end_pos) = self.level.get_end_coords();

        let coords = self.player.coords(world);
        if (coords - end_pos).length() <= END_TOLERANCE && self.current_world_name == end_world_name
        {
            self.status = GameStatus::Completed;
        }
    }

    pub fn update_player(&mut self, input_ctx: InputContext) {
        let dt = get_frame_time().min(0.05);

        self.change_world();
        self.step_physics(input_ctx, dt);
        self.check_end_transition();
    }

    fn reset_world(&mut self) {
        self.worlds.clear();
        self.world_names = self.level.init_level_physics(&mut self.worlds);

        let (world_name, start_pos) = self.level.get_start_coords();
        let mut start_world = Self::get_world_mut(&mut self.worlds, &world_name);
        self.player
            .init_world_physics_at(&mut start_world, start_pos);
    }

    pub fn reset(&mut self) {
        self.status = GameStatus::Playing;
        self.reset_world();
    }

    pub fn next_level(&mut self) {
        self.reset();
    }
}
