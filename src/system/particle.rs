use crate::entities::particle::Particle;
use macroquad::prelude::{Color, draw_circle};
use macroquad::shapes::draw_poly;
use rand::RngExt;
use std::f32::consts::PI;

pub struct ParticleSystem {
    pub(crate) particles: Vec<Particle>,
}

impl ParticleSystem {
    pub fn new() -> Self {
        Self {
            particles: Vec::with_capacity(512),
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    pub fn spawn(
        &mut self,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        lifetime: f32,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
        scale: f32,
    ) {
        self.particles
            .push(Particle::new(x, y, vx, vy, lifetime, r, g, b, a, scale));
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    pub fn spawn_range(
        &mut self,
        x: f32,
        y: f32,
        vx_min: f32,
        vx_max: f32,
        vy_min: f32,
        vy_max: f32,
        lifetime_min: f32,
        lifetime_max: f32,
        scale_min: f32,
        scale_max: f32,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
    ) {
        let mut rng = rand::rng();

        let vx = rng.random_range(vx_min..vx_max);
        let vy = rng.random_range(vy_min..vy_max);
        let lifetime = rng.random_range(lifetime_min..lifetime_max);
        let scale = rng.random_range(scale_min..scale_max);

        self.particles
            .push(Particle::new(x, y, vx, vy, lifetime, r, g, b, a, scale));
    }

    #[inline(always)]
    pub fn update(&mut self, delta: f32) {
        for p in &mut self.particles {
            p.update(delta);
        }
        self.particles.retain(|p| p.is_alive());
    }

    #[inline(always)]
    pub fn render(&self) {
        for p in &self.particles {
            let alpha = p.alpha();
            if alpha <= 0.0 {
                continue;
            }

            let color = Color::new(p.r, p.g, p.b, p.a * alpha);
            let radius = p.scale * 4.0;

            let mut rng = rand::rng();

            let random_bool = rng.random_bool(0.6);

            if random_bool {
                draw_circle(p.x, p.y, radius, color);
            } else {
                let sides: u8 = rng.random_range(4..24);
                let rot: f32 = rng.random_range(0.0..PI * 2.0);
                draw_poly(p.x, p.y, sides, radius, rot, color);
            }
        }
    }
}

impl Default for ParticleSystem {
    fn default() -> Self {
        Self::new()
    }
}
