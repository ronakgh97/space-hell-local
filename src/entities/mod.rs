pub mod emeny;
pub mod gear;
pub mod particle;
pub mod player;

use macroquad::prelude::Vec2;

#[derive(Clone, Debug)]
/// A generic position struct that can be used in any entity, such as the player, bullets, missiles, etc.
/// It contains the x and y coordinates of the entity, as well as a normal vector that can be used for aiming and movement calculations.
pub struct Position {
    pub x: f32,
    pub y: f32,
    pub normal: Vec2,
}
