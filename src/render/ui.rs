use crate::system::state::GameState;
use macroquad::camera::set_default_camera;
use macroquad::color::{GREEN, RED, WHITE};
use macroquad::input::mouse_position;
use macroquad::prelude::{Texture2D, draw_line, draw_text, draw_texture, get_fps};
use macroquad::shapes::draw_circle_lines;
use rand::RngExt;
use std::f32::consts::TAU;

// NOTE: Macroquad places the TOP-LEFT corner of the texture at the given (x, y).
// Drawing at (-width/2, -height/2) centres the background on world origin (0, 0),
// so the background spans (-1500, -1500) -> (1500, 1500) and the ship at (0, 0) starts
// at the exact center of the image.
#[allow(unused)]
pub fn render_static_background(texture2d: &Texture2D) {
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

    draw_text(&format!("FPS: {}", get_fps()), 10.0, 20.0, 20.0, GREEN);

    draw_text(
        &format!(
            "Camera: ({:.0}, {:.0})",
            camera.position.x, camera.position.y
        ),
        10.0,
        40.0,
        20.0,
        GREEN,
    );
    draw_text(
        &format!("Ship: ({:.0}, {:.0})", ship.position.x, ship.position.y),
        10.0,
        60.0,
        20.0,
        GREEN,
    );
    draw_text(
        &format!("Mouse: ({:.0}, {:.0})", m_x, m_y),
        10.0,
        80.0,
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
        100.0,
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
        140.0,
        20.0,
        GREEN,
    );
    draw_text(
        &format!("Angular Vel: {:.2}", ship.angular_velocity),
        10.0,
        160.0,
        20.0,
        GREEN,
    );

    let proc_stats = game_state
        .procedural_space
        .get_debug_stats(camera.position.x, camera.position.y);
    draw_text(
        &format!(
            "Cell: ({}, {})",
            proc_stats.current_cell_x, proc_stats.current_cell_y
        ),
        10.0,
        180.0,
        20.0,
        GREEN,
    );
    draw_text(
        &format!("Cells in range: {}", proc_stats.cells_in_range),
        10.0,
        200.0,
        20.0,
        GREEN,
    );
    draw_text(
        &format!("Total stars: {}", proc_stats.total_stars),
        10.0,
        220.0,
        20.0,
        GREEN,
    );
    draw_text(
        &format!(
            "Boost fuel: {}/{}",
            ship.boost_capacity.floor(),
            ship.max_boost_capacity
        ),
        10.0,
        240.0,
        20.0,
        GREEN,
    );
    draw_text(
        &format!(
            "Particles no: {}",
            game_state.particle_system.particles.len()
        ),
        10.0,
        260.0,
        20.0,
        GREEN,
    );
}
