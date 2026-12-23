//! Glass design tokens. No drawing code may hard-code these numbers.
use serde::Deserialize;

/// r, g, b in 0..=255 and alpha in 0..=1.
pub type Rgba = [f32; 4];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tokens { pub button: Button, pub look: Vec<Look>, pub veil: Veil }

/// Subtitle background from solid dark (-100) over clear (0) to solid light (+100). Pairs hold the value at 0 and at the ends.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Veil { pub dark: [f32; 3], pub light: [f32; 3], pub text_dark: [f32; 3], pub flip: i8, pub snap: i8, pub card: [f32; 2], pub panel: [f32; 2], pub border: [f32; 2], pub blur: [f32; 2], pub halo: f32, pub clear_until: f32 }
impl Veil {
    pub fn at(&self, c: [f32; 2], v: i8) -> f32 { c[0] + (c[1] - c[0]) * (v as f32).abs() / 100.0 }
    pub fn blur_at(&self, v: i8) -> f32 { self.blur[0] + (self.blur[1] - self.blur[0]) * ((v as f32).abs() / self.clear_until).min(1.0) }
    pub fn halo_at(&self, v: i8) -> f32 { self.halo * (1.0 - (v as f32).abs() / self.clear_until).max(0.0).sqrt() }
    /// Whether the card is light at `v`, given what it was before.
    pub fn light_at(&self, v: i8, was: bool) -> bool { if v >= self.flip { true } else if v <= -self.flip { false } else { was } }
    pub fn snapped(&self, v: i8) -> i8 { [-100, 0, 100].into_iter().find(|t: &i8| (*t as i32 - v as i32).abs() <= self.snap as i32).unwrap_or(v) }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look { pub key: String, pub name: String, pub back: Back, pub tint: [f32; 3] }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Back { Dark, Light, Solid }

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Button {
    pub radius: f32, pub min_height: f32, pub pad_x: f32, pub font_px: f32, pub font_weight: i32,
    pub backdrop_blur: f32, pub backdrop_saturate: f32, pub border_width: f32,
    pub press_scale: f32, pub transition_ms: u32,
    pub focus_ring: Ring, pub text_shadow: Shadow,
    pub neutral: Fill, pub primary: Fill, pub edge: Edge, pub label: Label, pub fallback: Fallback, pub depth: Depth,
}
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ring { pub width: f32, pub offset: f32, pub color: Rgba }
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shadow { pub y: f32, pub blur: f32, pub color: Rgba }
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fill { pub rest: Rgba, pub hover: Rgba, pub disabled: Rgba }
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge { pub border: Rgba, pub top: Rgba, pub top_pressed: Rgba, pub bottom: Rgba, pub shadow: Shadow, pub shadow_pressed: Shadow }
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Label { pub on_dark: Rgba, pub on_light: Rgba, pub disabled_alpha: f32 }
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fallback { pub fill: Rgba, pub border: Rgba }

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inset { pub y: f32, pub blur: f32, #[serde(default)] pub spread: f32, pub color: Rgba }
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Depth {
    pub amount: f32, pub amount_pressed: f32, pub thickness: f32, pub side_shade: f32, pub bevel_shade: f32, pub specular: f32, pub specular_power: f32, pub bevel: f32, pub bevel_max_ratio: f32,
    pub ior: f32, pub disp_exponent: f32, pub center_mag: f32, pub ca_k: f32,
    pub fresnel_exp: f32, pub fresnel_strength: f32, pub back_reflect: f32, pub light_angle_deg: f32,
    pub inner_top: Inset, pub inner_bottom: Inset, pub catchlight: Rgba, pub shadow: Shadow,
}

impl Tokens {
    pub fn parse(s: &str) -> Result<Self, String> { toml::from_str(s).map_err(|e| e.to_string()) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn shipped_tokens_load() { super::Tokens::parse(include_str!("../../../glass.tokens.toml")).unwrap(); }
}
