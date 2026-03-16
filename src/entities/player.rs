use crate::entities::Position;
use crate::entities::gear::Weapon;
use macroquad::math::vec2;
use macroquad::prelude::Vec2;
use rand::RngExt;

pub struct Spaceship {
    pub base_health: f32,
    pub base_atk: f32,
    pub max_speed: f32,
    pub boost_capacity: f32,
    pub max_boost_capacity: f32,
    pub position: Position,
    pub rotation: f32,
    pub velocity: Vec2,
    pub angular_velocity: f32,
    pub weapon: Weapon,
}

impl Spaceship {
    pub fn spawn_at(x: f32, y: f32) -> Spaceship {
        Spaceship {
            base_health: 100.0,
            base_atk: 10.0,
            max_speed: 525.0,
            boost_capacity: 100.0,
            max_boost_capacity: 250.0,
            position: Position {
                x,
                y,
                normal: vec2(0.0, 1.0),
            },
            rotation: 0.0,
            velocity: vec2(0.0, 0.0),
            angular_velocity: 0.0,
            weapon: Weapon::Bullet {
                position: Position {
                    x,
                    y,
                    normal: vec2(0.0, 1.0),
                },
            },
        }
    }

    pub fn random_spawn(x_range: f32, y_range: f32) -> Spaceship {
        let mut rng = rand::rng();

        let random_x = rng.random_range(-x_range..x_range);
        let random_y = rng.random_range(-y_range..y_range);

        Spaceship {
            base_health: 100.0,
            base_atk: 10.0,
            max_speed: 525.0,
            boost_capacity: 100.0,
            max_boost_capacity: 250.0,
            position: Position {
                x: random_x,
                y: random_y,
                normal: vec2(0.0, 1.0),
            },
            rotation: 0.0,
            velocity: vec2(0.0, 0.0),
            angular_velocity: 0.0,
            weapon: Weapon::Bullet {
                position: Position {
                    x: random_x,
                    y: random_y,
                    normal: vec2(0.0, 1.0),
                },
            },
        }
    }
}

pub struct Player {
    pub id: u128,
    pub name: String,
    pub spaceship: Spaceship,
}

impl Player {
    pub fn new(id: u128, name: &str, spaceship: Spaceship) -> Player {
        Self {
            id,
            name: name.to_string(),
            spaceship,
        }
    }
}
