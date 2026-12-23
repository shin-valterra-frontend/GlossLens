//! Glass button states as plain data: tokens + state -> style, and the 160 ms change between two.
use glass_tokens::{Button, Rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Rest, Hover, Pressed, Disabled }
/// `Primary` is tinted. Use it for the one main action (on/off) and nowhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Neutral, Primary }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backdrop { Dark, Light, /** reduced transparency or high contrast */ Solid }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    pub fill: Rgba, pub border: Rgba, pub top: Rgba, pub bottom: Rgba, pub shadow: Rgba, pub label: Rgba,
    pub shadow_y: f32, pub shadow_blur: f32, pub scale: f32, pub text_shadow: f32,
    /// 0 is flat, 1 is the full slab.
    pub depth: f32,
    /// How far the face has moved down, in logical pixels. The base stays put.
    pub sink: f32,
}

const NONE: Rgba = [0.0; 4];

pub fn style(t: &Button, kind: Kind, state: State, back: Backdrop, reduced_motion: bool) -> Style {
    let f = match kind { Kind::Neutral => t.neutral, Kind::Primary => t.primary };
    let pressed = state == State::Pressed;
    let sh = if pressed { t.edge.shadow_pressed } else { t.edge.shadow };
    let mut s = Style {
        // A pressed button on a pointer device is also hovered, as in the CSS.
        fill: match state { State::Rest => f.rest, State::Hover | State::Pressed => f.hover, State::Disabled => f.disabled },
        border: t.edge.border,
        top: if pressed { t.edge.top_pressed } else { t.edge.top },
        bottom: if pressed { NONE } else { t.edge.bottom },
        shadow: sh.color, shadow_y: sh.y, shadow_blur: sh.blur,
        // The article's rule for light pages: near-black label, no text shadow.
        label: if back == Backdrop::Light { t.label.on_light } else { t.label.on_dark },
        scale: if pressed && !reduced_motion { t.press_scale } else { 1.0 },
        text_shadow: if back == Backdrop::Light { 0.0 } else { t.text_shadow.color[3] },
        depth: if pressed { t.depth.amount_pressed } else { t.depth.amount },
        sink: if pressed && !reduced_motion { t.depth.thickness * (t.depth.amount - t.depth.amount_pressed) } else { 0.0 },
    };
    if state == State::Disabled { s.top = NONE; s.bottom = NONE; s.shadow = NONE; s.label[3] = t.label.disabled_alpha; s.depth = 0.0; }
    if back == Backdrop::Solid { s.fill = t.fallback.fill; s.sink = 0.0; s.border = t.fallback.border; s.depth = 0.0; }
    s
}

/// CSS `ease`, cubic-bezier(0.25, 0.1, 0.25, 1).
pub fn ease(x: f32) -> f32 {
    let b = |t: f32, a: f32, c: f32| 3.0 * (1.0 - t).powi(2) * t * a + 3.0 * (1.0 - t) * t * t * c + t.powi(3);
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..20 { let m = (lo + hi) / 2.0; if b(m, 0.25, 0.25) < x { lo = m } else { hi = m } }
    b((lo + hi) / 2.0, 0.1, 1.0)
}

/// Style `ms` after the change. With reduced motion the change is immediate.
pub fn transition(t: &Button, from: Style, to: Style, ms: f32, reduced_motion: bool) -> Style {
    if reduced_motion || ms >= t.transition_ms as f32 { return to; }
    let k = ease((ms / t.transition_ms as f32).max(0.0));
    let f = |a: f32, b: f32| a + (b - a) * k;
    let c = |a: Rgba, b: Rgba| std::array::from_fn(|i| f(a[i], b[i]));
    Style { fill: c(from.fill, to.fill), border: c(from.border, to.border), top: c(from.top, to.top), bottom: c(from.bottom, to.bottom),
        shadow: c(from.shadow, to.shadow), label: c(from.label, to.label), shadow_y: f(from.shadow_y, to.shadow_y),
        shadow_blur: f(from.shadow_blur, to.shadow_blur), scale: f(from.scale, to.scale), text_shadow: f(from.text_shadow, to.text_shadow), depth: f(from.depth, to.depth), sink: f(from.sink, to.sink) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t() -> Button { glass_tokens::Tokens::parse(include_str!("../../../glass.tokens.toml")).unwrap().button }
    #[test]
    fn press_shrinks_unless_motion_is_reduced() {
        assert_eq!(style(&t(), Kind::Primary, State::Pressed, Backdrop::Dark, false).scale, 0.97);
        assert_eq!(style(&t(), Kind::Primary, State::Pressed, Backdrop::Dark, true).scale, 1.0);
    }
    #[test]
    fn pressed_face_sinks_onto_a_fixed_base() {
        let (t, k) = (t(), Kind::Primary);
        let (r, p) = (style(&t, k, State::Rest, Backdrop::Dark, false), style(&t, k, State::Pressed, Backdrop::Dark, false));
        let base = |s: Style| s.sink + s.depth * t.depth.thickness;
        assert!(p.sink > 0.0 && (base(r) - base(p)).abs() < 1e-5);
    }
    #[test]
    fn disabled_keeps_outline_but_loses_depth() {
        let s = style(&t(), Kind::Neutral, State::Disabled, Backdrop::Dark, false);
        assert!(s.border[3] > 0.0 && s.shadow[3] == 0.0 && s.label[3] == 0.55);
    }
    /// WCAG contrast of the label on a primary button over plain white.
    #[test]
    fn primary_label_is_readable_on_a_light_backdrop() {
        let s = style(&t(), Kind::Primary, State::Rest, Backdrop::Light, false);
        let lum = |c: [f32; 3]| { let f = |v: f32| { let v = v / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
            0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]) };
        let bg = lum(std::array::from_fn(|i| 255.0 + (s.fill[i] - 255.0) * s.fill[3]));
        let fg = lum([s.label[0], s.label[1], s.label[2]]);
        let cr = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
        assert!(cr(bg, fg) >= 4.5 && cr(bg, 1.0) < 4.5, "dark {} white {}", cr(bg, fg), cr(bg, 1.0));
        println!("dark label {:.1}:1, white label {:.1}:1", cr(bg, fg), cr(bg, 1.0));
    }
    #[test]
    fn transition_starts_and_ends_on_the_exact_styles() {
        let (a, b) = (style(&t(), Kind::Neutral, State::Rest, Backdrop::Dark, false), style(&t(), Kind::Neutral, State::Hover, Backdrop::Dark, false));
        assert!((transition(&t(), a, b, 0.0, false).fill[3] - 0.18).abs() < 1e-3);
        assert_eq!(transition(&t(), a, b, 160.0, false), b);
        assert_eq!(transition(&t(), a, b, 0.0, true), b);
        assert!((ease(0.5) - 0.8024).abs() < 0.002); // value browsers give for `ease` at half time
    }
}
