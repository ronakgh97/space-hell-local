pub mod emeny;
pub mod gear;
pub mod particle;
pub mod player;

use macroquad::prelude::Vec2;

#[derive(Clone, Debug)]
/// A generic position struct for world-space entity coordinates.
/// `normal` stores the local up vector; forward is derived from rotation.
pub struct Position {
    pub x: f32,
    pub y: f32,
    pub normal: Vec2,
}
