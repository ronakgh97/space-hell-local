pub mod entities;
pub mod ui;

use macroquad::prelude::*;

pub const PLAYER_SPACESHIP: &[u8] = include_bytes!("../../assets/Player.png");
pub const BASIC_ENEMY_SPACESHIP: &[u8] = include_bytes!("../../assets/Basic.png");
pub const ELITE_ENEMY_SPACESHIP: &[u8] = include_bytes!("../../assets/Elite.png");
pub const BULLET: &[u8] = include_bytes!("../../assets/Bullet.png");
pub const SMOKE: &[u8] = include_bytes!("../../assets/Smoke.png");

pub async fn load_player_texture() -> anyhow::Result<Texture2D> {
    let player_texture = Texture2D::from_file_with_format(PLAYER_SPACESHIP, Some(ImageFormat::Png));
    player_texture.set_filter(FilterMode::Linear);
    Ok(player_texture)
}

pub async fn load_basic_enemy_texture() -> anyhow::Result<Texture2D> {
    let basic_enemy =
        Texture2D::from_file_with_format(BASIC_ENEMY_SPACESHIP, Some(ImageFormat::Png));
    basic_enemy.set_filter(FilterMode::Nearest);
    Ok(basic_enemy)
}

pub async fn load_tank_texture() -> anyhow::Result<Texture2D> {
    let tank_texture =
        Texture2D::from_file_with_format(ELITE_ENEMY_SPACESHIP, Some(ImageFormat::Png));
    tank_texture.set_filter(FilterMode::Nearest);
    Ok(tank_texture)
}

pub async fn load_bullet_texture() -> anyhow::Result<Texture2D> {
    let bullet_texture = Texture2D::from_file_with_format(BULLET, Some(ImageFormat::Png));
    bullet_texture.set_filter(FilterMode::Linear);
    Ok(bullet_texture)
}

pub async fn load_smoke_texture() -> anyhow::Result<Texture2D> {
    let smoke_texture = Texture2D::from_file_with_format(SMOKE, Some(ImageFormat::Png));
    smoke_texture.set_filter(FilterMode::Nearest);
    Ok(smoke_texture)
}
