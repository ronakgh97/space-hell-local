use crate::system::state::GameState;
use macroquad::camera::set_default_camera;
use macroquad::color::{GREEN, RED, WHITE};
use macroquad::input::mouse_position;
use macroquad::prelude::{Texture2D, draw_line, draw_text, draw_texture};
use macroquad::shapes::draw_circle_lines;
use rand::RngExt;
use std::f32::consts::TAU;

// NOTE: Macroquad places the TOP-LEFT corner of the texture at the given (x, y).
// Drawing at (-width/2, -height/2) centres the background on world origin (0, 0),
// so the background spans (-1500, -1500) -> (1500, 1500) and the ship at (0, 0) starts
// at the exact center of the image.
pub fn render_background(texture2d: &Texture2D) {
    draw_texture(
        texture2d,
        -texture2d.width() / 2.0,
        -texture2d.height() / 2.0,
        WHITE,
    );
}

#[inline(always)]
pub fn draw_crosshair(x: f32, y: f32) {
    let size = 30.0;

    let mut rng = rand::rng();

    let random_x = rng.random_range(-2.0..2.0);
    let random_y = rng.random_range(-2.0..2.0);

    draw_circle_lines(x + random_x, y + random_y, size - 15.0, 3.0, RED);
    draw_line(x - size + random_x, y, x + size + random_x, y, 2.0, WHITE);
    draw_line(x, y - size + random_y, x, y + size + random_y, 2.0, WHITE);
}

pub fn draw_debug(game_state: &GameState) {
    set_default_camera(); // Change to screen space for debug text

    let camera = &game_state.camera;
    let ship = &game_state.player.spaceship;
    let (m_x, m_y) = mouse_position();

    draw_text(
        &format!(
            "Camera: ({:.0}, {:.0})",
            camera.position.x, camera.position.y
        ),
        10.0,
        20.0,
        20.0,
        GREEN,
    );
    draw_text(
        &format!("Ship: ({:.0}, {:.0})", ship.position.x, ship.position.y),
        10.0,
        45.0,
        20.0,
        GREEN,
    );
    draw_text(
        &format!("Mouse: ({:.0}, {:.0})", m_x, m_y),
        10.0,
        70.0,
        20.0,
        GREEN,
    );
    let rotation_clamped = if ship.rotation < 0.0 {
        ship.rotation + TAU
    } else {
        ship.rotation % TAU
    };
    draw_text(
        &format!(
            "Rotation: {:.2} rad ({:.0} deg)",
            rotation_clamped,
            rotation_clamped.to_degrees()
        ),
        10.0,
        95.0,
        20.0,
        GREEN,
    );
    draw_text(
        &format!(
            "Normal: ({:.2}, {:.2})",
            ship.position.normal.x, ship.position.normal.y
        ),
        10.0,
        120.0,
        20.0,
        GREEN,
    );
    let vel_mag = ship.velocity.length();
    draw_text(
        &format!("Velocity: {:.0} / {:.0}", vel_mag, ship.max_speed),
        10.0,
        145.0,
        20.0,
        GREEN,
    );
    draw_text(
        &format!("Angular Vel: {:.2}", ship.angular_velocity),
        10.0,
        170.0,
        20.0,
        GREEN,
    );
}
