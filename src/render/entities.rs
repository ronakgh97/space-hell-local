use crate::entities::player::Player;
use crate::system::state::GameState;
use macroquad::prelude::*;
use std::f32::consts::PI;

const SPACESHIP_SCALE: f32 = 0.155;
const NAME_OFFSET_Y: f32 = 40.0;

/// Rotation offset that aligns the texture's "forward" direction with angle = 0 (facing right).
///   - Pointing RIGHT  → 0.0
///   - Pointing UP     → -FRAC_PI_2  (default)
///   - Pointing DOWN   → FRAC_PI_2
///   - Pointing LEFT   → PI
const TEXTURE_FORWARD_OFFSET: f32 = -PI / 2.0;

pub fn draw_spaceship(game_state: &GameState, spaceship_texture: &Texture2D) {
    render_spaceship(&game_state.player, spaceship_texture);
}

#[inline(always)]
pub fn render_spaceship(player: &Player, texture: &Texture2D) {
    let spaceship = &player.spaceship;
    let pos = vec2(spaceship.position.x, spaceship.position.y);

    let w = texture.width() * SPACESHIP_SCALE;
    let h = texture.height() * SPACESHIP_SCALE;

    let rotation = spaceship.rotation + TEXTURE_FORWARD_OFFSET;

    draw_texture_ex(
        texture,
        pos.x - w / 2.0,
        pos.y - h / 2.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            rotation,
            flip_y: true, // corrects Camera2D positive zoom_y vertical flip
            ..Default::default()
        },
    );

    draw_text(
        &player.name,
        pos.x - measure_text(&player.name, None, 20, 1.0).width / 2.0,
        pos.y - NAME_OFFSET_Y,
        15.0,
        WHITE,
    );
}
