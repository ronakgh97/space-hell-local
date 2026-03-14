use dashmap::DashMap;
use macroquad::color::Color;
use macroquad::prelude::{draw_circle, get_time};
use rand::RngExt;
use rand::SeedableRng;
use std::collections::hash_map::DefaultHasher;
use std::f32::consts::TAU;
use std::hash::{Hash, Hasher};

pub const RENDER_SIZE: f32 = 1024.0;
pub const STARS_PER_CHUNK: u32 = 96;

const MIN_STAR_SIZE: f32 = 0.8;
const MAX_STAR_SIZE: f32 = 2.5;

const MIN_STAR_BRIGHTNESS: f32 = 0.4;
const MAX_STAR_BRIGHTNESS: f32 = 1.8;

const MIN_BLOOM_INTENSITY: f32 = 0.3;
const MAX_BLOOM_INTENSITY: f32 = 4.0;
const TWINKLE_SPEED_MIN: f32 = 0.4;
const TWINKLE_SPEED_MAX: f32 = 7.0;

#[derive(Clone)]
pub struct Star {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub brightness: f32,
    pub color: [f32; 4],
    pub bloom_intensity: f32,
    pub twinkle_speed: f32,
    pub twinkle_offset: f32,
}

pub struct RenderData {
    pub stars: Vec<Star>,
}

pub struct ProceduralSpace {
    pub chunks: DashMap<(i32, i32), RenderData>,
    pub render_distance: f32,
    world_seed: u64,
}

impl ProceduralSpace {
    pub fn new(world_seed: u64, render_distance: f32) -> Self {
        Self {
            chunks: DashMap::new(),
            render_distance,
            world_seed,
        }
    }

    /// Pregenerates chunks around a specific point for smooth initial rendering.
    pub fn pregenerate(&self, center_x: f32, center_y: f32, radius_chunks: i32) {
        let cx = (center_x / RENDER_SIZE).floor() as i32;
        let cy = (center_y / RENDER_SIZE).floor() as i32;

        for dy in -radius_chunks..=radius_chunks {
            for dx in -radius_chunks..=radius_chunks {
                let key = (cx + dx, cy + dy);
                if !self.chunks.contains_key(&key) {
                    let chunk = Self::generate_chunk_data(key.0, key.1, self.world_seed);
                    self.chunks.insert(key, chunk);
                }
            }
        }
    }

    #[inline(always)]
    pub fn update(&self, camera_x: f32, camera_y: f32) {
        let cx = (camera_x / RENDER_SIZE).floor() as i32;
        let cy = (camera_y / RENDER_SIZE).floor() as i32;

        let radius_chunks = (self.render_distance / RENDER_SIZE).ceil() as i32 + 1;

        for dy in -radius_chunks..=radius_chunks {
            for dx in -radius_chunks..=radius_chunks {
                let key = (cx + dx, cy + dy);
                if !self.chunks.contains_key(&key) {
                    let chunk = Self::generate_chunk_data(key.0, key.1, self.world_seed);
                    self.chunks.insert(key, chunk);
                }
            }
        }

        let keys_to_remove: Vec<(i32, i32)> = self
            .chunks
            .iter()
            .filter(|entry| {
                let key = *entry.key();
                let chunk_cx = key.0 as f32 * RENDER_SIZE + RENDER_SIZE / 2.0;
                let chunk_cy = key.1 as f32 * RENDER_SIZE + RENDER_SIZE / 2.0;
                let dist = ((chunk_cx - camera_x).powi(2) + (chunk_cy - camera_y).powi(2)).sqrt();
                dist > self.render_distance * 1.5
            })
            .map(|entry| *entry.key())
            .collect();

        for key in keys_to_remove {
            self.chunks.remove(&key);
        }
    }

    #[inline(always)]
    fn generate_chunk_data(cx: i32, cy: i32, world_seed: u64) -> RenderData {
        let chunk_seed = hash_coords(cx, cy, world_seed);
        let stars = Self::generate_stars(cx, cy, chunk_seed);
        RenderData { stars }
    }

    // TODO: Use Poisson disc sampling for better distribution
    #[inline(always)]
    fn generate_stars(cx: i32, cy: i32, seed: u64) -> Vec<Star> {
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed);

        let base_x = cx as f32 * RENDER_SIZE;
        let base_y = cy as f32 * RENDER_SIZE;

        let mut stars = Vec::new();

        // Generate stars with random properties based on the chunk seed
        for _ in 0..STARS_PER_CHUNK {
            let x = rng.random_range(0.0..RENDER_SIZE);
            let y = rng.random_range(0.0..RENDER_SIZE);

            let size = rng.random_range(MIN_STAR_SIZE..MAX_STAR_SIZE);
            let brightness = rng.random_range(MIN_STAR_BRIGHTNESS..MAX_STAR_BRIGHTNESS);
            let color = choose_color(&mut rng);

            let bloom_intensity = rng.random_range(MIN_BLOOM_INTENSITY..MAX_BLOOM_INTENSITY);
            let twinkle_speed = rng.random_range(TWINKLE_SPEED_MIN..TWINKLE_SPEED_MAX);
            let twinkle_offset = rng.random_range(0.0..TAU);

            stars.push(Star {
                x: base_x + x,
                y: base_y + y,
                size,
                brightness,
                color,
                bloom_intensity,
                twinkle_speed,
                twinkle_offset,
            });
        }

        stars
    }

    #[inline(always)]
    pub fn render(&self, camera_x: f32, camera_y: f32) {
        let cx = (camera_x / RENDER_SIZE).floor() as i32;
        let cy = (camera_y / RENDER_SIZE).floor() as i32;

        let radius_chunks = (self.render_distance / RENDER_SIZE).ceil() as i32;

        let time = get_time() as f32;

        // Iterate over chunks within render distance and draw their stars
        for dy in -radius_chunks..=radius_chunks {
            for dx in -radius_chunks..=radius_chunks {
                let key = (cx + dx, cy + dy);
                if let Some(chunk) = self.chunks.get(&key) {
                    let chunk_center_x = key.0 as f32 * RENDER_SIZE + RENDER_SIZE / 2.0;
                    let chunk_center_y = key.1 as f32 * RENDER_SIZE + RENDER_SIZE / 2.0;

                    // Skip rendering if the chunk is outside the render distance
                    if ((chunk_center_x - camera_x).powi(2) + (chunk_center_y - camera_y).powi(2))
                        .sqrt()
                        > self.render_distance
                    {
                        continue;
                    }

                    for star in &chunk.stars {
                        let twinkle =
                            0.7 + 0.3 * (time * star.twinkle_speed + star.twinkle_offset).sin();
                        let current_brightness = star.brightness * twinkle;

                        let core_color = Color::new(
                            star.color[0],
                            star.color[1],
                            star.color[2],
                            current_brightness,
                        );
                        draw_circle(star.x, star.y, star.size, core_color);
                    }
                }
            }
        }
    }
}

#[inline(always)]
fn hash_coords(x: i32, y: i32, seed: u64) -> u64 {
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    x.hash(&mut hasher);
    y.hash(&mut hasher);
    hasher.finish()
}

#[inline(always)]
fn choose_color(rng: &mut rand::rngs::StdRng) -> [f32; 4] {
    let choice = rng.random_range(0..10);
    match choice {
        0 => [1.0, 1.0, 1.0, 1.0],
        1 => [0.9, 0.95, 1.0, 1.0],
        2 => [1.0, 0.95, 0.9, 1.0],
        3 => [0.8, 0.9, 1.0, 1.0],
        _ => [1.0, 1.0, 1.0, 1.0],
    }
}
