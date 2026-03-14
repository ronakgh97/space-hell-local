use crate::entities::Position;

pub enum Weapon {
    Bullet {
        position: Position,
    },
    ChargedShot {
        position: Position,
        charged_percentage: f32,
    },
    Missile {
        position: Position,
        target: Position,
        turn_rate: f32,
    },
}
