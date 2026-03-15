use macroquad::color::{Color, RED, YELLOW};
use macroquad::prelude::{draw_circle, draw_circle_lines, draw_line, get_time};
use rand::RngExt;
use rand::SeedableRng;
use std::collections::hash_map::DefaultHasher;
use std::f32::consts::TAU;
use std::hash::{Hash, Hasher};

/// Size of each grid cell in world coordinates.
/// Each cell contains STARS_PER_CELL stars.
/// This is NOT a visual boundary - just for seeding/deterministic generation.
const CELL_SIZE: f32 = 1024.0;

/// Number of stars to generate for each cell.
pub const STARS_PER_CELL: u32 = 128;

const MIN_STAR_SIZE: f32 = 0.8;
const MAX_STAR_SIZE: f32 = 2.5;
const MIN_STAR_BRIGHTNESS: f32 = 0.4;
const MAX_STAR_BRIGHTNESS: f32 = 1.8;
const TWINKLE_SPEED_MIN: f32 = 0.4;
const TWINKLE_SPEED_MAX: f32 = 7.0;

/// Procedural space generator that creates space stuffs on-the-fly based on camera position.
/// Uses deterministic seeding so the same cell always produces the same stars.
pub struct ProceduralSpace {
    /// The circular render radius around the camera.
    /// Only stars within this distance from camera are rendered.
    pub radius: f32,
    /// Seed for the entire world - determines all star positions/colors.
    pub world_seed: u64,
}

/// Debug statistics about the procedural generation
#[derive(Clone, Copy)]
pub struct ProcDebugStats {
    /// Number of cells currently within render radius.
    pub cells_in_range: u32,
    /// Total stars being rendered this frame (cells * stars_per_cell).
    pub total_stars: u32,
    /// The cell coordinate where the camera is currently located.
    pub current_cell_x: i32,
    pub current_cell_y: i32,
}

impl ProceduralSpace {
    pub fn new(world_seed: u64, radius: f32) -> Self {
        Self { radius, world_seed }
    }

    /// Calculate debug statistics about current rendering state.
    /// Returns info about cells and stars being rendered.
    pub fn get_debug_stats(&self, camera_x: f32, camera_y: f32) -> ProcDebugStats {
        // Convert camera world position to cell coordinates (grid-based)
        let camera_cell_x = (camera_x / CELL_SIZE).floor() as i32;
        let camera_cell_y = (camera_y / CELL_SIZE).floor() as i32;

        // How many cells to check in each direction from camera's cell.
        let cells_to_check = (self.radius / CELL_SIZE).ceil() as i32 + 1;

        let mut cells_in_range = 0;

        // Iterate over a square grid around the camera cell
        for offset_y in -cells_to_check..=cells_to_check {
            for offset_x in -cells_to_check..=cells_to_check {
                // Calculate actual cell coordinates by adding offset
                let current_cell_x = camera_cell_x + offset_x;
                let current_cell_y = camera_cell_y + offset_y;

                // Calculate this cell's center position in world space
                let cell_center_world_x = current_cell_x as f32 * CELL_SIZE + CELL_SIZE / 2.0;
                let cell_center_world_y = current_cell_y as f32 * CELL_SIZE + CELL_SIZE / 2.0;

                let distance_from_camera = ((cell_center_world_x - camera_x).powi(2)
                    + (cell_center_world_y - camera_y).powi(2))
                .sqrt();

                if distance_from_camera <= self.radius {
                    cells_in_range += 1;
                }
            }
        }

        ProcDebugStats {
            cells_in_range,
            total_stars: cells_in_range * STARS_PER_CELL,
            current_cell_x: camera_cell_x,
            current_cell_y: camera_cell_y,
        }
    }

    /// Render all stars within the circular radius around the camera position.
    /// Stars are generated on-the-fly using deterministic seeding.
    /// Same world position always produces identical stars (thanks to seed).
    #[inline(always)]
    pub fn render(&self, camera_x: f32, camera_y: f32) {
        // Draw yellow circle showing the render boundary
        draw_circle_lines(camera_x, camera_y, self.radius, 2.0, YELLOW);

        let time = get_time() as f32;

        // Divide world position by CELL_SIZE and floor to get cell coordinate
        let camera_cell_x = (camera_x / CELL_SIZE).floor() as i32;
        let camera_cell_y = (camera_y / CELL_SIZE).floor() as i32;

        // Divide radius by cell size to get cell radius, then +1 for safety buffer
        // radius=4096, CELL_SIZE=1024 → (4096/1024).ceil() + 1 = 4 + 1 = 5
        let cells_to_check = (self.radius / CELL_SIZE).ceil() as i32 + 1;

        // Iterate over nearby cells in a square pattern
        for offset_y in -cells_to_check..=cells_to_check {
            for offset_x in -cells_to_check..=cells_to_check {
                // Current cell coordinates = camera's cell + offset
                let current_cell_x = camera_cell_x + offset_x;
                let current_cell_y = camera_cell_y + offset_y;

                // Calculate cell center in world space
                // Cell (0,0) spans world [0,1024]×[0,1024], center at (512, 512)
                // We us cell_coord * CELL_SIZE + CELL_SIZE/2,
                // because cell_coord * CELL_SIZE gives us the top-left corner of the cell in world space,
                // and adding CELL_SIZE/2 moves us to the center of that cell.
                let cell_center_world_x = current_cell_x as f32 * CELL_SIZE + CELL_SIZE / 2.0;
                let cell_center_world_y = current_cell_y as f32 * CELL_SIZE + CELL_SIZE / 2.0;

                // Calculate distance from camera to this cell's center
                let distance_from_camera = ((cell_center_world_x - camera_x).powi(2)
                    + (cell_center_world_y - camera_y).powi(2))
                .sqrt();

                // If cell center is outside our render circle, skip it entirely
                if distance_from_camera > self.radius {
                    continue;
                }

                // Draw cell boundary
                // Top-left corner of this cell in world coordinates
                let cell_corner_x = current_cell_x as f32 * CELL_SIZE;
                let cell_corner_y = current_cell_y as f32 * CELL_SIZE;

                // Draw all 4 edges of the cell in red
                // Top edge
                draw_line(
                    cell_corner_x,
                    cell_corner_y,
                    cell_corner_x + CELL_SIZE,
                    cell_corner_y,
                    1.0,
                    RED,
                );
                // Left edge
                draw_line(
                    cell_corner_x,
                    cell_corner_y,
                    cell_corner_x,
                    cell_corner_y + CELL_SIZE,
                    1.0,
                    RED,
                );
                // Right edge
                draw_line(
                    cell_corner_x + CELL_SIZE,
                    cell_corner_y,
                    cell_corner_x + CELL_SIZE,
                    cell_corner_y + CELL_SIZE,
                    1.0,
                    RED,
                );
                // Bottom edge
                draw_line(
                    cell_corner_x,
                    cell_corner_y + CELL_SIZE,
                    cell_corner_x + CELL_SIZE,
                    cell_corner_y + CELL_SIZE,
                    1.0,
                    RED,
                );

                // Use world seed + cell coordinates to create unique seed per cell
                // Same cell always gets same seed -> same stars
                let cell_seed = hash_coordinates(current_cell_x, current_cell_y, self.world_seed);

                let mut rng = rand::rngs::StdRng::seed_from_u64(cell_seed);

                // Calculate cell's origin (top-left corner) for star positioning
                let cell_origin_x = current_cell_x as f32 * CELL_SIZE;
                let cell_origin_y = current_cell_y as f32 * CELL_SIZE;

                // TODO: Use poisson sampling
                for _ in 0..STARS_PER_CELL {
                    // Random position within this cell's bounds
                    let star_x = cell_origin_x + rng.random_range(0.0..CELL_SIZE);
                    let star_y = cell_origin_y + rng.random_range(0.0..CELL_SIZE);

                    let star_size = rng.random_range(MIN_STAR_SIZE..MAX_STAR_SIZE);
                    let star_brightness =
                        rng.random_range(MIN_STAR_BRIGHTNESS..MAX_STAR_BRIGHTNESS);
                    let star_color = choose_random_color(&mut rng);

                    let twinkle_speed = rng.random_range(TWINKLE_SPEED_MIN..TWINKLE_SPEED_MAX);
                    let twinkle_offset = rng.random_range(0.0..TAU);

                    // Calculate current brightness with time-based twinkle
                    let twinkle = 0.7 + 0.3 * (time * twinkle_speed + twinkle_offset).sin();
                    let current_brightness = star_brightness * twinkle;

                    // Draw the star
                    draw_circle(
                        star_x,
                        star_y,
                        star_size,
                        Color::new(
                            star_color[0],
                            star_color[1],
                            star_color[2],
                            current_brightness,
                        ),
                    );
                }
            }
        }
    }
}

/// Hash function to create deterministic seed from cell coordinates and world seed.
#[inline(always)]
fn hash_coordinates(cell_x: i32, cell_y: i32, world_seed: u64) -> u64 {
    let mut hasher = DefaultHasher::new();
    world_seed.hash(&mut hasher);
    cell_x.hash(&mut hasher);
    cell_y.hash(&mut hasher);
    hasher.finish() // Get final 64-bit hash
}

/// Pick a random star color based on rarity weights.
/// Returns RGB color as [f32; 4] with alpha = 1.0
#[inline(always)]
fn choose_random_color(rng: &mut rand::rngs::StdRng) -> [f32; 4] {
    let choice = rng.random_range(0..10);
    match choice {
        0 => [1.0, 1.0, 1.0, 1.0],  // White (40%)
        1 => [0.9, 0.95, 1.0, 1.0], // Blue-white (10%)
        2 => [1.0, 0.95, 0.9, 1.0], // Yellow-white (10%)
        3 => [0.8, 0.9, 1.0, 1.0],  // Light blue (10%)
        _ => [1.0, 1.0, 1.0, 1.0],  // Default white (30%)
    }
}
