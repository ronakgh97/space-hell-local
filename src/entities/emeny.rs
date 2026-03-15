use crate::entities::Position;
use macroquad::prelude::Vec2;

pub struct Enemy {
    pub base_health: f32,
    pub base_atk: f32,
    pub base_speed: f32,
    pub max_speed: f32,
    pub position: Position,
    pub rotation: f32,
    pub velocity: Vec2,
    pub enemy_type: EnemyType,
}

pub enum EnemyType {
    Basic,
    Fast,
    Elite,
}
