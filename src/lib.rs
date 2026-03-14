pub mod args;
pub mod entities;
pub mod render;
pub mod system;

use crate::render::entities::draw_spaceship;
use crate::render::ui::{draw_crosshair, render_background};
use crate::system::state::{
    GameState, handle_aiming, handle_movements, mouse_lerp, movement_step, update_camera,
};
use macroquad::input::mouse_position;
use macroquad::prelude::{Texture2D, Vec2, set_camera, set_default_camera};

#[inline(always)]
pub fn update_all_systems(game_state: &mut GameState, delta: f32) {
    mouse_lerp(&mut Vec2::from(mouse_position()));
    handle_aiming(&mut game_state.player.spaceship, &game_state.camera, delta);
    handle_movements(game_state, delta);
    movement_step(&mut game_state.player.spaceship, delta);
    update_camera(game_state, delta);
}

pub fn render_game(
    game_state: &GameState,
    background_texture: &Texture2D,
    spaceship_texture: &Texture2D,
) {
    let camera = &game_state.camera;

    set_camera(&camera.active_camera());
    render_background(background_texture);
    draw_spaceship(game_state, spaceship_texture);

    set_default_camera();
    let (m_x, m_y) = mouse_position();
    draw_crosshair(m_x, m_y);
}
