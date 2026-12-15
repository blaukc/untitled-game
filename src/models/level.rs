use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;

use macroquad::{
    color::WHITE,
    file::load_string,
    math::{Rect, vec2},
    texture::{DrawTextureParams, FilterMode, Texture2D, draw_texture_ex, load_texture},
};
use rapier2d::prelude::*;
use strum::FromRepr;
use tiled::{Layer, LayerTile, Loader, Map, Object, TileLayer};

use crate::models::vec2f::{Vec2f, vec2f};

#[derive(Debug, Clone, Copy, PartialEq, Eq, FromRepr)]
#[repr(u32)]
pub enum Boundary {
    Wall = 0,
    Stair = 1,
    StairRight = 2,
    StairLeft = 3,
}

pub struct Level {
    map: Map,
    texture: Texture2D,
}

impl Level {
    const MAP_LAYER: &str = "map";
    const BOUNDARY_LAYER: &str = "boundary";
    const OBJECTS_LAYER: &str = "objects";
    const START_OBJECT: &str = "start";
    const END_OBJECT: &str = "end";

    pub async fn new(name: &str) -> Self {
        let map_path = format!("assets/levels/{name}/map.tmx");
        let map_bytes = load_string(&map_path).await.unwrap().into_bytes();

        let reader_path = map_path.clone();
        let mut loader =
            Loader::with_reader(move |path: &Path| -> std::io::Result<Cursor<Vec<u8>>> {
                if path == Path::new(&reader_path) {
                    Ok(Cursor::new(map_bytes.clone()))
                } else {
                    Err(std::io::ErrorKind::NotFound.into())
                }
            });

        let map = loader.load_tmx_map(&map_path).unwrap();

        let image_path = map
            .tilesets()
            .iter()
            .find_map(|tileset| tileset.image.as_ref())
            .map(|image| image.source.to_string_lossy().into_owned())
            .expect("level tileset needs an image");

        let texture = load_texture(&image_path).await.unwrap();
        texture.set_filter(FilterMode::Nearest);

        Self { map, texture }
    }

    fn iter_map_group_layers(&self) -> impl Iterator<Item = Layer<'_>> {
        self.map
            .layers()
            .filter(|layer| layer.as_group_layer().is_some())
    }

    fn map_center_offset(&self) -> Vec2f {
        vec2f(self.map.width as f32 / 2.0, self.map.height as f32 / 2.0)
    }

    fn get_map_layer(&self, group_name: &str) -> Option<TileLayer<'_>> {
        self.iter_map_group_layers()
            .filter(|layer| layer.name == group_name)
            .filter_map(|layer| layer.as_group_layer())
            .find_map(|group| {
                group
                    .layers()
                    .find(|layer| layer.name == Self::BOUNDARY_LAYER)?
                    .as_tile_layer()
            })
    }

    fn find_object_world(&self, object_name: &str) -> Option<(String, Vec2f)> {
        self.iter_map_group_layers().find_map(|layer| {
            let group = layer.as_group_layer()?;
            let object_layer = group
                .layers()
                .find(|child| child.name == Self::OBJECTS_LAYER)?
                .as_object_layer()?;
            let object = object_layer
                .objects()
                .find(|object| object.name == object_name)?;

            Some((layer.name.clone(), self.get_object_coords(object)))
        })
    }

    fn get_object_coords(&self, object: Object) -> Vec2f {
        let tile_x = (object.x / self.map.tile_width as f32).floor();
        let tile_y = (object.y / self.map.tile_height as f32).floor();
        vec2f(tile_x, tile_y) - self.map_center_offset()
    }

    pub fn get_start_coords(&self) -> (String, Vec2f) {
        self.find_object_world(Self::START_OBJECT)
            .expect("Expected start object")
    }

    pub fn get_end_coords(&self) -> (String, Vec2f) {
        self.find_object_world(Self::END_OBJECT)
            .expect("Expected end object")
    }

    pub fn get_current_boundary(&self, group_name: &str, coord: Vec2f) -> Option<Boundary> {
        let Some(map_layer) = self.get_map_layer(&group_name) else {
            return None;
        };
        let tiled_coords = coord + self.map_center_offset();

        let Some(tile) =
            map_layer.get_tile(tiled_coords.x.round() as i32, tiled_coords.y.round() as i32)
        else {
            return None;
        };

        Boundary::from_repr(tile.id())
    }

    pub fn is_coord_wall(&self, group_name: &str, coord: Vec2f) -> bool {
        self.get_current_boundary(group_name, coord)
            .is_some_and(|boundary| boundary == Boundary::Wall)
    }

    fn add_wall_physics(&self, world: &mut PhysicsWorld, pos: Vec2f) {
        let body = RigidBodyBuilder::fixed()
            .translation(pos.to_rapier())
            .build();
        let body_handle = world.bodies.insert(body);

        let collider = ColliderBuilder::cuboid(0.5, 0.5).friction(0.0).build();
        world
            .colliders
            .insert_with_parent(collider, body_handle, &mut world.bodies);
    }

    fn add_stair_sensor(&self, world: &mut PhysicsWorld, pos: Vec2f, boundary: Boundary) {
        let collider = ColliderBuilder::cuboid(0.5, 0.5)
            .translation(pos.to_rapier())
            .sensor(true)
            .user_data(boundary as u128)
            .build();
        world.colliders.insert(collider);
    }

    fn init_map_physics(&self, world: &mut PhysicsWorld, world_name: &str) {
        world.gravity = Vector::ZERO;
        let Some(TileLayer::Finite(map_layer)) = self.get_map_layer(&world_name) else {
            return;
        };
        let center = self.map_center_offset();

        for y in 0..self.map.height {
            for x in 0..self.map.width {
                let Some(tile) = map_layer.get_tile(x as i32, y as i32) else {
                    continue;
                };
                let Some(boundary) = Boundary::from_repr(tile.id()) else {
                    continue;
                };
                let pos = vec2f(x as f32, y as f32) - center;

                match boundary {
                    Boundary::Wall => self.add_wall_physics(world, pos),
                    Boundary::Stair | Boundary::StairRight | Boundary::StairLeft => {
                        self.add_stair_sensor(world, pos, boundary);
                    }
                }
            }
        }
    }

    pub fn init_level_physics(&self, worlds: &mut HashMap<String, PhysicsWorld>) -> Vec<String> {
        let mut names = Vec::new();

        self.iter_map_group_layers().for_each(|layer| {
            let world_name = layer.name.clone();
            let mut world = PhysicsWorld::new();
            self.init_map_physics(&mut world, &world_name);

            names.push(world_name.clone());
            worlds.insert(world_name, world);
        });

        names
    }

    fn world_map_layer(&self, world_name: &str) -> Option<TileLayer<'_>> {
        self.iter_map_group_layers()
            .find(|layer| layer.name == world_name)
            .and_then(|layer| layer.as_group_layer())
            .and_then(|group| {
                group
                    .layers()
                    .find(|layer| layer.name == Self::MAP_LAYER)
                    .and_then(|layer| layer.as_tile_layer())
            })
    }

    fn draw_tile(&self, tile: &LayerTile, dest: Rect) {
        let tileset = tile.get_tileset();
        let columns = tileset.columns.max(1);
        let tile_w = tileset.tile_width as f32;
        let tile_h = tileset.tile_height as f32;
        let spacing = tileset.spacing as f32;
        let margin = tileset.margin as f32;

        let col = tile.id() % columns;
        let row = tile.id() / columns;
        let source = Rect::new(
            margin + col as f32 * (tile_w + spacing),
            margin + row as f32 * (tile_h + spacing),
            tile_w,
            tile_h,
        );

        draw_texture_ex(
            &self.texture,
            dest.x,
            dest.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dest.w, dest.h)),
                source: Some(source),
                flip_x: tile.flip_h,
                flip_y: tile.flip_v,
                ..Default::default()
            },
        );
    }

    fn draw_tile_layer(&self, layer: &TileLayer, origin: Vec2f, tile_size: f32) {
        for y in 0..self.map.height {
            for x in 0..self.map.width {
                let Some(tile) = layer.get_tile(x as i32, y as i32) else {
                    continue;
                };

                let dest = origin + vec2f(x as f32 * tile_size, y as f32 * tile_size);
                self.draw_tile(&tile, Rect::new(dest.x, dest.y, tile_size, tile_size));
            }
        }
    }

    pub fn draw_world(&self, world_name: &str) {
        let Some(tile_layer) = self.world_map_layer(world_name) else {
            return;
        };

        let origin = vec2f(
            -(self.map.width as f32) / 2.0 - 0.5,
            -(self.map.height as f32) / 2.0 - 0.5,
        );
        self.draw_tile_layer(&tile_layer, origin, 1.0);
    }
}
