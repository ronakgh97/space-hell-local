pub mod particle;
pub mod procedural;
pub mod state;

fn to_normalized_rgba(r: u8, g: u8, b: u8, a: u8) -> (f32, f32, f32, f32) {
    let inv255 = 1.0_f32 / 255.0_f32;
    (
        r as f32 * inv255,
        g as f32 * inv255,
        b as f32 * inv255,
        a as f32 * inv255,
    )
}

#[allow(unused)]
fn palette_to_normalized(palette: &[(u8, u8, u8, u8)]) -> Vec<(f32, f32, f32, f32)> {
    palette
        .iter()
        .map(|&(r, g, b, a)| to_normalized_rgba(r, g, b, a))
        .collect()
}
