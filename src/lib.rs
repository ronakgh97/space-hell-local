pub mod args;
pub mod entities;
pub mod render;
pub mod system;

use crate::render::entities::draw_spaceship;
use crate::render::ui::draw_crosshair;
use crate::system::state::{
    GameState, handle_aiming, handle_movements, mouse_lerp, movement_step, spaceship_refills,
};
use macroquad::input::mouse_position;
use macroquad::prelude::{Texture2D, Vec2, set_camera, set_default_camera};

#[inline(always)]
pub fn update_all_systems(game_state: &mut GameState, delta: f32) {
    mouse_lerp(&mut Vec2::from(mouse_position()));
    handle_aiming(&mut game_state.player.spaceship, &game_state.camera, delta);
    handle_movements(game_state, delta);
    spaceship_refills(game_state, delta);
    movement_step(&mut game_state.player.spaceship, delta);
    game_state
        .camera
        .update(&game_state.player.spaceship, delta);
    game_state.particle_system.update(delta);
}

#[inline(always)]
pub fn render_game(
    game_state: &GameState,
    spaceship_texture: &Texture2D,
    particle_texture: Option<&Texture2D>,
) {
    let camera = &game_state.camera;

    set_camera(&camera.active_camera());
    game_state
        .procedural_space
        .render(camera.position.x, camera.position.y);
    game_state.particle_system.render(particle_texture);
    draw_spaceship(game_state, spaceship_texture);

    set_default_camera();
    let (m_x, m_y) = mouse_position();
    draw_crosshair(m_x, m_y);
}
