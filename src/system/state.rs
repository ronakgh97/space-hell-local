use crate::entities::emeny::Enemy;
use crate::entities::player::{Player, Spaceship};
use crate::system::particle::ParticleSystem;
use crate::system::procedural::ProceduralSpace;
use dashmap::DashMap;
use macroquad::input::{KeyCode, is_key_down, mouse_position};
use macroquad::math::FloatExt;
use macroquad::prelude::{Camera2D, Vec2, get_fps, screen_height, screen_width, vec2};
use rand::RngExt;
use std::f32::consts::{PI, TAU};

const THRUST_FORCE: f32 = 225.0;
const STRAFE_FORCE: f32 = 155.0;
const TURN_TORQUE: f32 = 6.0;
const LINEAR_DRAG: f32 = 0.999;
const ANGULAR_DRAG: f32 = 0.98;

const BASE_CAMERA_ZOOM: f32 = 1.75;
const BASE_CAMERA_LERP: f32 = 2.00;
const MOUSE_LERP: f32 = 0.25;
pub struct GameState {
    pub player: Player,
    pub enemy_map: DashMap<u128, Enemy>,
    pub camera: WorldCamera,
    pub procedural_space: ProceduralSpace,
    pub particle_system: ParticleSystem,
}

impl GameState {
    pub fn new(player: Player, procedural_space: ProceduralSpace) -> Self {
        let camera = WorldCamera::new(
            player.spaceship.position.x,
            player.spaceship.position.y,
            BASE_CAMERA_ZOOM,
        );
        Self {
            player,
            enemy_map: DashMap::new(),
            camera,
            procedural_space,
            particle_system: ParticleSystem::new(),
        }
    }
}

pub struct WorldCamera {
    pub position: Vec2,
    pub rotation: f32,
    pub target_position: Vec2,
    pub zoom_factor: f32,
}

impl WorldCamera {
    pub fn new(x: f32, y: f32, zoom: f32) -> Self {
        Self {
            position: vec2(x, y),
            rotation: 0.0,
            target_position: vec2(x, y),
            zoom_factor: zoom,
        }
    }

    #[inline(always)]
    pub fn update(&mut self, target: &Spaceship, delta: f32) {
        self.target_position = vec2(target.position.x, target.position.y);

        let speed = target.velocity.length();
        let speed_ratio = (speed / target.max_speed).clamp(0.0, 1.0);

        let target_zoom = BASE_CAMERA_ZOOM - speed_ratio * 0.75;
        let target_lerp = BASE_CAMERA_LERP + speed_ratio * 6.75;

        self.zoom_factor = self.zoom_factor.lerp(target_zoom, 1.75 * delta);

        let position_lerp_factor = target_lerp * delta;

        self.position = self
            .position
            .lerp(self.target_position, position_lerp_factor);
    }

    #[inline(always)]
    pub fn active_camera(&self) -> Camera2D {
        let zoom_x = 2.0 / screen_width();
        let zoom_y = 2.0 / screen_height();
        Camera2D {
            target: self.position,
            rotation: self.rotation.to_degrees(),
            zoom: vec2(zoom_x * self.zoom_factor, zoom_y * self.zoom_factor),
            ..Default::default()
        }
    }
}

#[inline(always)]
pub fn handle_movements(game_state: &mut GameState, time_delta: f32) {
    let spaceship = &mut game_state.player.spaceship;
    let normal = spaceship.position.normal;

    let forward = normal;
    let backward = -normal;
    let left = vec2(normal.y, -normal.x);
    let right = vec2(-normal.y, normal.x);

    let mut force = vec2(0.0, 0.0);

    if is_key_down(KeyCode::W) {
        force += forward * THRUST_FORCE;
    }
    if is_key_down(KeyCode::S) {
        force += backward * THRUST_FORCE;
    }
    if is_key_down(KeyCode::A) {
        force += left * STRAFE_FORCE;
    }
    if is_key_down(KeyCode::D) {
        force += right * STRAFE_FORCE;
    }

    if is_key_down(KeyCode::LeftShift) && spaceship.boost_capacity > 5.0 {
        spaceship.boost_capacity -= 15.00 * time_delta;
        force += forward * THRUST_FORCE * 1.75;

        let back_x = spaceship.position.x - forward.x * 24.0;
        let back_y = spaceship.position.y - forward.y * 24.0;

        // Blue thrust
        game_state.particle_system.spawn_range(
            back_x, back_y, -60.0, 60.0, 50.0, 100.0, 0.1, 0.4, 0.5, 2.5, 0.3, 0.7, 1.0, 0.7,
        );

        // White inner thurst
        game_state.particle_system.spawn_range(
            back_x, back_y, -20.0, 20.0, 20.0, 50.0, 0.1, 0.2, 0.5, 2.0, 0.75, 0.75, 0.75, 1.0,
        );
    }

    let speed_ratio = (spaceship.velocity.length() / spaceship.max_speed).clamp(0.0, 1.0);

    // TODO: Add more factors
    if spaceship.velocity.length() > spaceship.max_speed * 0.5 {
        let left_wing_x = spaceship.position.x + left.x * 24.0;
        let left_wing_y = spaceship.position.y + left.y * 24.0;
        let right_wing_x = spaceship.position.x + right.x * 24.0;
        let right_wing_y = spaceship.position.y + right.y * 24.0;

        // Left wing trail
        game_state.particle_system.spawn_range(
            left_wing_x,
            left_wing_y,
            -2.0,
            1.0,
            -2.0,
            2.0,
            0.4,
            0.8,
            0.3,
            0.8,
            0.75,
            0.75,
            0.75,
            speed_ratio,
        );

        // Right wing trail
        game_state.particle_system.spawn_range(
            right_wing_x,
            right_wing_y,
            -2.0,
            1.0,
            -2.0,
            2.0,
            0.4,
            0.8,
            0.3,
            0.8,
            0.75,
            0.75,
            0.75,
            speed_ratio,
        );
    }

    spaceship.velocity += force * time_delta;
}

#[inline(always)]
pub fn spaceship_refills(game_state: &mut GameState, delta: f32) {
    // TODO: Add refill cooldown
    let refill_rate = 2.5 * delta;
    game_state.player.spaceship.boost_capacity = (game_state.player.spaceship.boost_capacity
        + refill_rate)
        .clamp(0.0, game_state.player.spaceship.max_boost_capacity);
}

/// Updates the spaceship's rotation via angular velocity (torque)
#[inline(always)]
pub fn handle_aiming(spaceship: &mut Spaceship, camera: &WorldCamera, delta: f32) {
    let target = calculate_aim_angle(spaceship, camera);

    let diff = (target - spaceship.rotation + PI).rem_euclid(TAU) - PI;

    let torque = diff.clamp(-1.0, 1.0) * TURN_TORQUE;
    spaceship.angular_velocity += torque * delta;

    spaceship.position.normal = vec2(spaceship.rotation.cos(), spaceship.rotation.sin());
}

/// Applies drag to velocity and angular velocity, then integrates position/rotation
#[inline(always)]
pub fn movement_step(spaceship: &mut Spaceship, delta: f32) {
    let frames = delta * get_fps() as f32;
    let linear_decay = LINEAR_DRAG.powf(frames);
    let angular_decay = ANGULAR_DRAG.powf(frames);

    spaceship.velocity *= linear_decay;
    spaceship.angular_velocity *= angular_decay;

    let speed = spaceship.velocity.length();
    if speed > spaceship.max_speed {
        spaceship.velocity = spaceship.velocity.normalize() * spaceship.max_speed;
    }

    spaceship.position.x += spaceship.velocity.x * delta;
    spaceship.position.y += spaceship.velocity.y * delta;
    spaceship.rotation += spaceship.angular_velocity * delta;

    add_alive_movements(spaceship, delta);

    // Experimental
    // let to_lerp = spaceship.rotation + spaceship.angular_velocity * delta;                                                                 • rust
    // spaceship.rotation = lerp_angle(spaceship.rotation, to_lerp, 0.5);

    spaceship.position.normal = vec2(spaceship.rotation.cos(), spaceship.rotation.sin());
}

#[inline(always)]
pub fn mouse_lerp(current_mouse_pos: &mut Vec2) {
    let get_mouse = mouse_position();
    let target = vec2(get_mouse.0, get_mouse.1);
    *current_mouse_pos = target.lerp(*current_mouse_pos, MOUSE_LERP);
}

#[inline(always)]
fn add_alive_movements(spaceship: &mut Spaceship, delta: f32) {
    let mut rng = rand::rng();

    let speed_ratio = (spaceship.velocity.length() / spaceship.max_speed).clamp(0.1, 1.0);

    let random_x = rng.random_range(-100.0 * speed_ratio - 25.0..100.0 * speed_ratio + 25.0);
    let random_y = rng.random_range(-100.0 * speed_ratio - 25.0..100.0 * speed_ratio + 25.0);

    spaceship.position.x += random_x * delta;
    spaceship.position.y += random_y * delta;

    // let target_x = spaceship.position.x + random_x * delta;
    // let target_y = spaceship.position.y + random_y * delta;
    //
    // spaceship.position.x = spaceship.position.x.lerp(target_x, 2.0 * delta);
    // spaceship.position.y = spaceship.position.y.lerp(target_y, 2.0 * delta);
}

/// Interpolates between two angles, correctly handling wraparound at 2*PI radians.
/// Rem_euclid always returns a positive value, giving a clean [-PI, PI] wrap
#[allow(unused)]
#[inline(always)]
pub fn lerp_angle(current: f32, target: f32, t: f32) -> f32 {
    let diff = (target - current + PI).rem_euclid(TAU) - PI;
    current + diff * t.clamp(0.0, 1.0)
}

#[inline(always)]
fn calculate_aim_angle(spaceship: &Spaceship, camera: &WorldCamera) -> f32 {
    let (mouse_x, mouse_y) = mouse_position();
    let half_w = screen_width() / 2.0;
    let half_h = screen_height() / 2.0;

    let ship_screen_x = spaceship.position.x - camera.position.x + half_w;
    let ship_screen_y = spaceship.position.y - camera.position.y + half_h;

    let dx = mouse_x - ship_screen_x;
    let dy = mouse_y - ship_screen_y;

    dy.atan2(dx)
}
