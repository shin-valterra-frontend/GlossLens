// Colours are blended in sRGB values, not linear light, because CSS does so and the design is matched to it.
struct Btn {
  rect: vec4f,    // x, y, w, h in physical pixels, before press scaling
  fill: vec4f, border: vec4f, top: vec4f, bottom: vec4f, shadow: vec4f, label: vec4f, ring: vec4f,
  a: vec4f,       // shadow y, shadow blur, scale (dpr * press), radius
  b: vec4f,       // border width, ring offset, ring width, text shadow strength, negative for a white one
  c: vec4f,       // depth 0..1, label layer, dpr, how far the face has sunk
  d1: vec4f,      // bevel, ior, displacement exponent, magnification
  d2: vec4f,      // colour split, fresnel exponent, fresnel strength, back reflection
  d3: vec4f,      // unit vector towards the light (y down), deep shadow y, deep shadow blur
  itop: vec4f, itop_g: vec4f, ibot: vec4f, ibot_g: vec4f, // inner light and shade; g = y, blur, spread
  catch_c: vec4f, dshadow: vec4f,
  slab: vec4f,    // thickness, side shade, bevel shade, specular strength
  misc: vec4f,    // body opacity, kind of art (1 knob, 2 sheet, 3 glow) and its value
}
struct Frame { size: vec2f, dir: vec2f, sigma: f32, saturate: f32, pad: vec2f }
@group(0) @binding(0) var<uniform> F: Frame;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;
@group(1) @binding(0) var<storage, read> B: array<Btn>;
@group(1) @binding(1) var labels: texture_2d_array<f32>;

struct V { @builtin(position) p: vec4f, @location(0) @interpolate(flat) i: u32 }
@vertex fn vs_full(@builtin(vertex_index) i: u32) -> V {
  return V(vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0), 0u);
}
@fragment fn fs_copy(v: V) -> @location(0) vec4f { return textureSampleLevel(src, smp, v.p.xy / F.size, 0.0); }
@fragment fn fs_blur(v: V) -> @location(0) vec4f {
  var c = vec3f(0.0); var n = 0.0; let r = i32(ceil(F.sigma * 3.0));
  for (var k = -r; k <= r; k++) {
    let w = exp(-f32(k * k) / (2.0 * F.sigma * F.sigma));
    c += w * textureSampleLevel(src, smp, (v.p.xy + F.dir * f32(k)) / F.size, 0.0).rgb; n += w;
  }
  c /= n;
  let l = dot(c, vec3f(0.213, 0.715, 0.072)); // CSS saturate() weights
  return vec4f(clamp(mix(vec3f(l), c, F.saturate), vec3f(0.0), vec3f(1.0)), 1.0);
}

@vertex fn vs_btn(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> V {
  let r = B[n].rect; let m = 48.0 * B[n].c.z;
  let q = vec2f(f32(i & 1u), f32((i >> 1u) & 1u));
  let p = r.xy - m + q * (r.zw + 2.0 * m);
  return V(vec4f(p.x / F.size.x * 2.0 - 1.0, 1.0 - p.y / F.size.y * 2.0, 0.0, 1.0), n);
}
fn sd(p: vec2f, h: vec2f, r: f32) -> f32 {
  let k = min(r, min(h.x, h.y)); let q = abs(p) - h + k;
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - k;
}
fn erf2(x: vec2f) -> vec2f {
  let s = sign(x); let a = abs(x); var r = 1.0 + (0.278393 + (0.230389 + 0.078108 * (a * a)) * a) * a; r *= r; return s - s / (r * r);
}
// Gaussian-blurred rounded box: exact across x, summed over y.
fn box_shadow(p: vec2f, h: vec2f, rad: f32, s: f32) -> f32 {
  let r = min(rad, min(h.x, h.y)); let lo = max(-3.0 * s, p.y - h.y); let hi = min(3.0 * s, p.y + h.y);
  if (hi <= lo) { return 0.0; }
  let st = (hi - lo) / 24.0; var v = 0.0;
  for (var i = 0; i < 24; i++) {
    let y = lo + (f32(i) + 0.5) * st;
    let d = min(h.y - r - abs(p.y - y), 0.0); let e = h.x - r + sqrt(max(0.0, r * r - d * d));
    let g = 0.5 + 0.5 * erf2((p.x + vec2f(-e, e)) * (0.70710678 / s));
    v += (g.y - g.x) * exp(-y * y / (2.0 * s * s)) / (2.5066283 * s) * st;
  }
  return v;
}
fn over(c: vec3f, s: vec4f, k: f32) -> vec3f { return mix(c, s.rgb, s.a * k); }

fn soft(d: f32, sc: f32) -> f32 { return clamp(0.5 - d * sc, 0.0, 1.0); }
fn put(q: vec4f, c: vec3f, a: f32) -> vec4f { return vec4f(c * a, a) + q * (1.0 - a); }

// Knobs, sheets of glass and the light behind them. p is in logical pixels from the middle. These lie on what is already drawn.
fn art(b: Btn, p: vec2f, h: vec2f, sc: f32) -> vec4f {
  let r = min(b.a.w, min(h.x, h.y)); let d = sd(p, h, r); var q = vec4f(0.0);
  if (b.misc.y > 4.5) {
    // The last bar is shorter, as the last line of a paragraph is.
    var m = 1e3; for (var i = 0; i < 3; i++) { let w = select(9.0, 5.5, i == 2); m = min(m, sd(p - vec2f(w - 9.0, f32(i) * 5.5 - 5.5), vec2f(w, 1.0), 1.0)); }
    q = put(q, b.top.rgb, b.top.a * (0.55 * exp(-pow(max(m, 0.0) / 2.2, 2.0)) + 0.45 * exp(-max(m, 0.0) / 3.6)) * smoothstep(15.0, 8.0, max(m, 0.0))); return put(q, b.label.rgb, b.label.a * soft(m, sc));
  }
  if (b.misc.y > 3.5) {
    let body = soft(d, sc); q = vec4f(0.0, 0.0, 0.0, b.shadow.a * box_shadow(p - vec2f(0.0, b.a.x), h, r, max(b.a.y * 0.5, 0.01)) * (1.0 - body)); q = put(q, b.top.rgb, b.top.a * body);
    return put(q, b.border.rgb, b.border.a * clamp(0.5 - (abs(d + 0.6) - 0.6) * sc, 0.0, 1.0));
  }
  if (b.misc.y > 2.5) { let k = clamp(1.0 - length(p / h), 0.0, 1.0); let a = b.top.a * k * k * (3.0 - 2.0 * k); return vec4f(b.top.rgb * a, a); }
  if (b.misc.y > 1.5) {
    let body = soft(d, sc); let y = clamp(p.y / h.y * 0.5 + 0.5, 0.0, 1.0); let x = clamp(p.x / h.x * 0.5 + 0.5, 0.0, 1.0);
    q = vec4f(0.0, 0.0, 0.0, b.shadow.a * box_shadow(p - vec2f(0.0, b.a.x), h, r, max(b.a.y * 0.5, 0.01)) * (1.0 - body));
    let f = mix(b.top, b.bottom, smoothstep(0.0, 1.0, y)); q = put(q, f.rgb, f.a * body);
    // Light falls in from the upper left and fades across the sheet; a second, thin band makes it look like glass.
    let lit = b.border.a * (0.34 * pow(clamp(1.0 - x * 0.75 - y * 0.9, 0.0, 1.0), 2.0) + 0.05 * smoothstep(0.03, 0.0, abs(x * 0.8 + y * 0.35 - 0.62) - 0.05)); q = put(q, vec3f(1.0), lit * body);
    // Edge: bright above, almost gone below, with a dark line under it.
    let rim = clamp(0.5 - (abs(d + 0.5) - 0.5) * sc, 0.0, 1.0); q = put(q, b.border.rgb, rim * b.border.a * mix(1.0, 0.22, smoothstep(0.0, 0.8, y)));
    return put(q, vec3f(0.0), 0.25 * b.border.a * clamp(0.5 - (abs(d + 1.7) - 0.6) * sc, 0.0, 1.0) * smoothstep(0.55, 1.0, y));
  }
  // The arc leaves a quarter open at the bottom; its angle runs clockwise from the lower left.
  let l = length(p); let R = h.x - 4.0; let a = atan2(p.x, -p.y); let e = 2.35619449; let t = clamp((a + e) / (2.0 * e), 0.0, 1.0);
  let at = b.misc.z * 2.0 * e - e; let u = vec2f(sin(at), -cos(at)); let ends = min(length(p - R * vec2f(-0.70710678, 0.70710678)), length(p - R * vec2f(0.70710678, 0.70710678)));
  let arc = max(soft(abs(l - R) - 3.5, sc) * step(abs(a), e), soft(ends - 3.5, sc));
  let on = max(clamp((b.misc.z - t) * 2.0 * e * R * sc + 0.5, 0.0, 1.0) * step(abs(a), e), step(p.x, 0.0) * step(e, abs(a))) * step(0.001, b.misc.z);
  let col = mix(b.top.rgb, b.bottom.rgb, t);
  q = put(q, mix(col * 0.35 + 0.12, col, on), arc);
  let along = dot(p, u); let side = abs(dot(p, vec2f(-u.y, u.x))); q = put(q, vec3f(1.0), soft(max(abs(along - R) - 6.0, side - 1.1), sc));
  let K = R - 11.0; let I = K * 0.64;
  let sh = 0.55 * exp(-pow(max(length(p - vec2f(0.0, 5.0)) - K + 3.0, 0.0) / 6.0, 2.0)) * step(l, R - 4.5); q = vec4f(q.rgb * (1.0 - sh), sh + q.a * (1.0 - sh));
  let y = p.y / K; q = put(q, mix(vec3f(0.45, 0.45, 0.49), vec3f(0.30, 0.31, 0.35), y * 0.5 + 0.5), 0.86 * soft(l - K, sc));
  q = put(q, vec3f(1.0), 0.16 * soft(l - K, sc) * pow(clamp(0.5 - p.x / K * 0.5 - p.y / K * 0.6, 0.0, 1.0), 2.0));
  q = put(q, vec3f(1.0), 0.32 * soft(abs(l - K + 0.7) - 0.7, sc) * clamp(-y, 0.0, 1.0));
  let dot_ = length(p - u * (K + I) * 0.5); q = put(q, vec3f(0.16, 0.17, 0.2), soft(dot_ - 4.4, sc)); q = put(q, col, soft(dot_ - 2.6, sc));
  q = put(q, mix(vec3f(0.05, 0.07, 0.09), vec3f(0.10, 0.13, 0.16), p.y / I * 0.5 + 0.5), soft(l - I, sc));
  return put(q, vec3f(1.0), 0.18 * soft(abs(l - I - 0.5) - 0.6, sc) * clamp(p.y / I, 0.0, 1.0));
}

// A finished picture, such as a paragraph with colours of its own.
struct Pic { rect: vec4f, size: vec2f, alpha: f32, pad: f32 }
@group(0) @binding(3) var<uniform> P: Pic;
struct VP { @builtin(position) p: vec4f, @location(0) uv: vec2f }
@vertex fn vs_pic(@builtin(vertex_index) i: u32) -> VP {
  let q = vec2f(f32(i & 1u), f32((i >> 1u) & 1u)); let p = P.rect.xy + q * P.rect.zw;
  return VP(vec4f(p.x / P.size.x * 2.0 - 1.0, 1.0 - p.y / P.size.y * 2.0, 0.0, 1.0), q);
}
@fragment fn fs_pic(v: VP) -> @location(0) vec4f { return textureSampleLevel(src, smp, v.uv, 0.0) * P.alpha; }

@fragment fn fs_btn(v: V) -> @location(0) vec4f {
  let b = B[v.i]; let sc = b.a.z; let h = b.rect.zw * 0.5 / b.c.z;
  let p = (v.p.xy - b.rect.xy - b.rect.zw * 0.5 - vec2f(0.0, b.c.w * b.c.z)) / sc;
  if (b.misc.y > 0.5) { 
    let ink = textureSampleLevel(labels, smp, p / (h * 2.0) + 0.5, i32(b.c.y), 0.0).r * step(abs(p.x), h.x) * step(abs(p.y), h.y); return put(art(b, p, h, sc) * b.misc.x, b.label.rgb, ink * b.label.a); }
  let r = min(b.a.w, min(h.x, h.y)); let bw = b.b.x; let ph = h - bw; let pr = r - bw;
  let cov = clamp(0.5 - sd(p, h, r) * sc, 0.0, 1.0);
  let inn = clamp(0.5 - sd(p, ph, pr) * sc, 0.0, 1.0);
  let dep = b.c.x;
  // Rounded edge: `edge` is 1 at the rim and 0 on the flat top, so the normal tips over like a real slab.
  let d = sd(p, h, r);
  let g = normalize(vec2f(sd(p + vec2f(0.5, 0.0), h, r) - sd(p - vec2f(0.5, 0.0), h, r), sd(p + vec2f(0.0, 0.5), h, r) - sd(p - vec2f(0.0, 0.5), h, r)) + vec2f(1e-6));
  let edge = 1.0 - clamp(-d / b.d1.x, 0.0, 1.0);
  let nz = sqrt(max(1.0 - edge * edge, 0.0));
  // The slab bends what is behind it, strongest at the rim, with a slight colour split.
  let off = -g * b.d1.x * b.d1.w * pow(edge, b.d1.z) * (b.d1.y - 1.0) * 2.0 * sc * dep;
  let uv = v.p.xy / F.size;
  var c = vec3f(textureSampleLevel(src, smp, uv + off * (1.0 - b.d2.x) / F.size, 0.0).r,
                textureSampleLevel(src, smp, uv + off / F.size, 0.0).g,
                textureSampleLevel(src, smp, uv + off * (1.0 + b.d2.x) / F.size, 0.0).b);
  c = over(c, b.fill, 1.0);
  // Thickness: shade gathers at the bottom, light along the top.
  c = over(c, b.ibot, dep * (1.0 - box_shadow(p - vec2f(0.0, b.ibot_g.x), ph - b.ibot_g.z, pr - b.ibot_g.z, b.ibot_g.y * 0.5)));
  c = over(c, b.itop, dep * (1.0 - box_shadow(p - vec2f(0.0, b.itop_g.x), ph - b.itop_g.z, pr - b.itop_g.z, b.itop_g.y * 0.5)));
  let N = vec3f(g * edge, nz);
  let L = normalize(vec3f(b.d3.xy, 0.9)); let H = normalize(L + vec3f(0.0, 0.0, 1.0));
  c *= 1.0 + dep * b.slab.z * dot(g, b.d3.xy) * edge * edge;
  c += dep * b.slab.w * pow(max(dot(N, H), 0.0), b.itop_g.w * 4.0) * smoothstep(0.15, 0.45, edge);
  let lit = clamp(dot(g, b.d3.xy) * 0.5 + 0.5, 0.0, 1.0);
  c += dep * (pow(1.0 - nz, b.d2.y) * b.d2.z * lit * lit + pow(edge, b.d2.y) * b.d2.w * (1.0 - lit) * 0.5);
  c = over(c, b.catch_c, dep * inn * (1.0 - clamp(0.5 - sd(p + vec2f(0.0, 1.0), ph, pr) * sc, 0.0, 1.0)));
  c = over(c, b.bottom, (1.0 - dep) * inn * (1.0 - clamp(0.5 - sd(p + vec2f(0.0, 1.0), ph, pr) * sc, 0.0, 1.0)));
  c = over(c, b.top, inn * (1.0 - clamp(0.5 - sd(p - vec2f(0.0, 1.0), ph, pr) * sc, 0.0, 1.0)));
  c = over(c, b.border, 1.0 - inn);
  let t = textureSampleLevel(labels, smp, p / (h * 2.0) + 0.5, i32(b.c.y), 0.0).rg;
  c = over(c, vec4f(vec3f(step(b.b.w, -0.001)), min(abs(b.b.w) * t.g, 1.0)), 1.0);
  c = over(c, b.label, t.r);
  // Text without a body lies on what is already drawn, so it must not pick up the desktop's colour.
  if (b.misc.x == 0.0) { c = mix(select(vec3f(step(b.b.w, -0.001)), b.label.rgb, b.b.w == 0.0), b.label.rgb, t.r); }
  // Outside the shape: only the shadow and the focus ring. Premultiplied alpha.
  // Side wall: the same outline lower down. Only the part the face does not hide is seen.
  let T = vec2f(0.0, b.slab.x * dep);
  let sp = vec2f(p.x, p.y - clamp(p.y, 0.0, T.y)); // sweep of the outline from the face to the base
  let wall = clamp(0.5 - sd(sp, h, r) * sc, 0.0, 1.0) * step(0.001, T.y);
  let low = sd(p - T, h, r);
  var w = over(textureSampleLevel(src, smp, uv, 0.0).rgb, b.fill, 1.0) * (1.0 - b.slab.y);
  w += dep * 0.5 * b.catch_c.a * clamp(1.0 + low / 1.2, 0.0, 1.0) * clamp(0.5 - low * sc, 0.0, 1.0); // light caught by the lower rim
  let s1 = b.shadow.a * box_shadow(p - T - vec2f(0.0, b.a.x), h, r, max(b.a.y * 0.5, 0.01));
  let s2 = dep * dep * b.dshadow.a * box_shadow(p - T - vec2f(0.0, b.d3.z), h, r, b.d3.w * 0.5);
  let body = max(cov, wall);
  let sa = (1.0 - (1.0 - s1) * (1.0 - s2)) * (1.0 - body);
  let o = sd(sp, h, r) - b.b.y; let ra = b.ring.a * clamp(o * sc + 0.5, 0.0, 1.0) * clamp((b.b.z - o) * sc + 0.5, 0.0, 1.0);
  // A see-through body still keeps its text solid.
  let op = mix(b.misc.x, 1.0, max(t.r * b.label.a, min(t.g * abs(b.b.w), 1.0)));
  var q = vec4f(b.shadow.rgb * sa + (c * cov + w * (body - cov)) * op, sa + body * op);
  q = vec4f(b.ring.rgb * ra, ra) + q * (1.0 - ra);
  return q;
}
