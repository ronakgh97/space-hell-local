use crate::entities::Position;

pub enum Weapon {
    Bullet {
        x: f64,
        y: f64,
    },
    Ray {
        starting_position: Position,
        ending_position: Position,
    },
    Missile {
        position: Position,
    },
}
