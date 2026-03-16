#[allow(clippy::too_many_arguments)]
#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub lifetime: f32,
    pub lifetime_max: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
    pub scale: f32,
}

#[allow(clippy::too_many_arguments)]
impl Particle {
    pub fn new(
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
    ) -> Self {
        Self {
            x,
            y,
            vx,
            vy,
            lifetime,
            lifetime_max: lifetime,
            r,
            g,
            b,
            a,
            scale,
        }
    }

    #[inline(always)]
    pub fn update(&mut self, delta: f32) {
        self.x += self.vx * delta;
        self.y += self.vy * delta;
        self.lifetime -= delta;
    }

    #[inline(always)]
    pub fn update_squared(&mut self, delta: f32) {
        self.x += self.vx * delta;
        self.y += self.vy * delta;
        self.lifetime -= delta * (self.lifetime / self.lifetime_max).clamp(0.0, 1.0).powi(2);
    }

    #[inline(always)]
    pub fn update_exponential(&mut self, delta: f32) {
        self.x += self.vx * delta;
        self.y += self.vy * delta;
        self.lifetime -= delta * (self.lifetime / self.lifetime_max).clamp(0.0, 1.0);
    }

    #[inline(always)]
    pub fn is_alive(&self) -> bool {
        self.lifetime > 0.0
    }

    #[inline(always)]
    pub fn alpha(&self) -> f32 {
        if self.lifetime_max > 0.0 {
            (self.lifetime / self.lifetime_max).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }
}
