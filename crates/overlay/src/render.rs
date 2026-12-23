//! Draws glass buttons over a backdrop texture. The backdrop is blurred once and shared by every
//! button, so glass never samples other glass.
use crate::button::Style;
use glass_tokens::{Button, Rgba};
use wgpu::util::DeviceExt;

/// Metal can only show BGRA on screen.
pub const FMT: wgpu::TextureFormat = if cfg!(target_os = "macos") { wgpu::TextureFormat::Bgra8Unorm } else { wgpu::TextureFormat::Rgba8Unorm };
/// The system's own graphics interface.
pub const API: wgpu::Backends = if cfg!(target_os = "macos") { wgpu::Backends::METAL } else { wgpu::Backends::DX12 };

/// One button to draw. `rect` is x, y, w, h in physical pixels.
pub struct Item<'a> { pub rect: [f32; 4], pub style: Style, pub label: &'a str, pub focused: bool,
    /// Outline colour that marks the chosen one among several.
    pub mark: Option<Rgba>,
    /// Text size in logical pixels, corner radius, opacity of the body, and whether the text may take two lines.
    pub px: f32, pub radius: f32, pub opacity: f32, pub wrap: bool, pub font: crate::text::Font, /** text at the left edge */ pub left: bool, /** drawn by the shader instead of the button */ pub art: Art, /** only this part of the target, in physical pixels */ pub clip: Option<[f32; 4]> }

/// What is not a glass button. Colours come from the style, `top` and `bottom`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Art { None, /** a volume knob with its arc, 0 to 1 */ Knob(f32), /** a see-through sheet laid over what is already drawn, from `top` down to `bottom` */ Sheet, /** a soft light behind the glass, in the colour `top` */ Glow, /** a plain pane in the colour `top` with an even edge */ Pane, /** three thin bars in the colour `label` that give off light in the colour `top` */ Bars }
impl Art { fn code(self) -> [f32; 3] { match self { Art::None => [0.0; 3], Art::Knob(v) => [1.0, v, 0.0], Art::Sheet => [2.0, 0.0, 0.0], Art::Glow => [3.0, 0.0, 0.0], Art::Pane => [4.0, 0.0, 0.0], Art::Bars => [5.0, 0.0, 0.0] } } }

impl<'a> Item<'a> {
    pub fn button(t: &Button, rect: [f32; 4], style: Style, label: &'a str) -> Self {
        Self { rect, style, label, focused: false, mark: None, px: t.font_px, radius: t.radius, opacity: 1.0, wrap: false, font: Default::default(), left: false, art: Art::None, clip: None }
    }
}

#[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Btn { rect: [f32; 4], fill: [f32; 4], border: [f32; 4], top: [f32; 4], bottom: [f32; 4], shadow: [f32; 4], label: [f32; 4], ring: [f32; 4], a: [f32; 4], b: [f32; 4], c: [f32; 4],
    d1: [f32; 4], d2: [f32; 4], d3: [f32; 4], itop: [f32; 4], itop_g: [f32; 4], ibot: [f32; 4], ibot_g: [f32; 4], catch: [f32; 4], dshadow: [f32; 4], slab: [f32; 4], misc: [f32; 4] }
#[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Frame { size: [f32; 2], dir: [f32; 2], sigma: f32, saturate: f32, pad: [f32; 2] }

/// What to do with what is already in the target.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Paint { /** draw the backdrop first */ Backdrop, /** start from transparent */ Clear, /** draw on top */ Keep }

pub struct Soft { soft: wgpu::TextureView, raw: wgpu::TextureView }

/// Part of the target that a clip leaves, or nothing.
fn cut(c: Option<[f32; 4]>, t: &wgpu::Texture) -> Option<[u32; 4]> {
    let (w, h) = (t.width() as f32, t.height() as f32); let c = c.unwrap_or([0.0, 0.0, w, h]); let (x, y) = (c[0].clamp(0.0, w), c[1].clamp(0.0, h)); let (r, b) = ((c[0] + c[2]).clamp(0.0, w), (c[1] + c[3]).clamp(0.0, h));
    (r - x >= 1.0 && b - y >= 1.0).then(|| [x as u32, y as u32, (r - x) as u32, (b - y) as u32])
}

/// Pictures that are kept, by key, with the count of draws since they were last used.
type Pics = std::cell::RefCell<std::collections::HashMap<u64, (wgpu::TextureView, u32)>>;
pub struct Renderer { pub dev: wgpu::Device, pub q: wgpu::Queue, smp: wgpu::Sampler, copy: wgpu::RenderPipeline, blur: wgpu::RenderPipeline, btn: wgpu::RenderPipeline, pic: wgpu::RenderPipeline, pics: Pics,
    /// Drawn labels, kept because the glass repaints 30 times a second while the words stay the same.
    masks: std::cell::RefCell<std::collections::HashMap<String, std::rc::Rc<Vec<u8>>>> }

fn unit(c: Rgba) -> [f32; 4] { [c[0] / 255.0, c[1] / 255.0, c[2] / 255.0, c[3]] }

impl Renderer {
    pub fn new(dev: wgpu::Device, q: wgpu::Queue) -> Self {
        let m = dev.create_shader_module(wgpu::include_wgsl!("glass.wgsl"));
        let pipe = |vs, fs, blend| dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(fs), layout: None,
            vertex: wgpu::VertexState { module: &m, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState { module: &m, entry_point: Some(fs), compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: FMT, blend, write_mask: wgpu::ColorWrites::ALL })] }),
            primitive: wgpu::PrimitiveState { topology: if vs != "vs_full" { wgpu::PrimitiveTopology::TriangleStrip } else { Default::default() }, ..Default::default() },
            depth_stencil: None, multisample: Default::default(), multiview_mask: None, cache: None });
        let (copy, blur, btn) = (pipe("vs_full", "fs_copy", None), pipe("vs_full", "fs_blur", None),
            pipe("vs_btn", "fs_btn", Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING)));
        let pic = pipe("vs_pic", "fs_pic", Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING));
        let smp = dev.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        Self { masks: Default::default(), pics: Default::default(), copy, blur, btn, pic, smp, dev, q }
    }

    /// Lays a picture (colours already multiplied by their opacity) on the target. `make` runs only for a key not seen lately.
    pub fn picture(&self, target: &wgpu::Texture, rect: [f32; 4], key: u64, alpha: f32, clip: Option<[f32; 4]>, make: impl FnOnce() -> (u32, u32, Vec<u8>)) {
        let Some(c) = cut(clip, target) else { return }; let mut pics = self.pics.borrow_mut();
        if pics.len() > 160 { pics.retain(|_, p| p.1 < 400); if pics.len() > 400 { pics.clear(); } } for p in pics.values_mut() { p.1 += 1; }
        let e = pics.entry(key).or_insert_with(|| { let (w, h, px) = make();
            (self.dev.create_texture_with_data(&self.q, &wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[], texture_binding_view_dimension: None }, Default::default(), &px).create_view(&Default::default()), 0) });
        e.1 = 0; let u: [f32; 8] = [rect[0], rect[1], rect[2], rect[3], target.width() as f32, target.height() as f32, alpha, 0.0];
        let ub = self.dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::bytes_of(&u), usage: wgpu::BufferUsages::UNIFORM });
        let g = self.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.pic.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&e.0) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.smp) }, wgpu::BindGroupEntry { binding: 3, resource: ub.as_entire_binding() }] });
        let mut en = self.dev.create_command_encoder(&Default::default());
        { let mut p = en.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &target.create_view(&Default::default()), depth_slice: None, resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })], ..Default::default() });
          p.set_scissor_rect(c[0], c[1], c[2], c[3]); p.set_pipeline(&self.pic); p.set_bind_group(0, &g, &[]); p.draw(0..4, 0..1); }
        self.q.submit([en.finish()]);
    }

    /// An off-screen picture to draw into and save.
    pub fn canvas(&self, w: u32, h: u32) -> wgpu::Texture {
        self.dev.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
            format: FMT, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[], texture_binding_view_dimension: None })
    }
    pub fn save(&self, t: &wgpu::Texture, path: &std::path::Path) {
        let (w, h) = (t.width(), t.height()); let row = (w * 4).next_multiple_of(256);
        let buf = self.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut en = self.dev.create_command_encoder(&Default::default());
        en.copy_texture_to_buffer(t.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, t.size());
        self.q.submit([en.finish()]); buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap()); self.dev.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let m = buf.slice(..).get_mapped_range().unwrap(); let mut data: Vec<u8> = m.chunks(row as usize).flat_map(|l| l[..w as usize * 4].to_vec()).collect();
        if FMT == wgpu::TextureFormat::Bgra8Unorm { data.chunks_exact_mut(4).for_each(|p| p.swap(0, 2)); }
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), w, h); e.set_color(png::ColorType::Rgba); e.write_header().unwrap().write_image_data(&data).unwrap();
    }

    fn frame(&self, t: &Button, dpr: f32, size: [f32; 2], p: &wgpu::RenderPipeline, dir: [f32; 2], saturate: f32, v: &wgpu::TextureView) -> wgpu::BindGroup {
        let f = Frame { size, dir, sigma: t.backdrop_blur * dpr, saturate, pad: [0.0; 2] };
        let ub = self.dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::bytes_of(&f), usage: wgpu::BufferUsages::UNIFORM });
        self.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(0), entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: ub.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(v) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.smp) }] })
    }

    /// Blurs the area behind the window once; every piece of glass in the frame shares the result.
    pub fn soften(&self, t: &Button, dpr: f32, back: &wgpu::Texture, part: Option<[u32; 4]>) -> Soft {
        // A blur of 0 would divide by zero in the kernel: anything below 0.6 is as sharp as it gets.
        let owned; let t: &Button = if t.backdrop_blur < 0.6 { owned = Button { backdrop_blur: 0.6, ..t.clone() }; &owned } else { t };
        let size = [back.width() as f32, back.height() as f32];
        let tex = || self.dev.create_texture(&wgpu::TextureDescriptor { label: None, size: back.size(), mip_level_count: 1, sample_count: 1,
            dimension: wgpu::TextureDimension::D2, format: FMT, view_formats: &[], texture_binding_view_dimension: None, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING })
            .create_view(&Default::default());
        let (mid, soft, raw) = (tex(), tex(), back.create_view(&Default::default()));
        let mut en = self.dev.create_command_encoder(&Default::default());
        for (to, dir, sat, from) in [(&mid, [1.0, 0.0], 1.0, &raw), (&soft, [0.0, 1.0], t.backdrop_saturate, &mid)] {
            let mut p = en.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })], ..Default::default() });
            if let Some(r) = part { p.set_scissor_rect(r[0], r[1], r[2], r[3]); }
            p.set_pipeline(&self.blur); p.set_bind_group(0, &self.frame(t, dpr, size, &self.blur, dir, sat, from), &[]); p.draw(0..3, 0..1);
        }
        self.q.submit([en.finish()]); Soft { soft, raw }
    }

    /// `back` must be the area behind `target`, same size. Previews paint it with `Paint::Backdrop`;
    /// a real overlay does not, because the desktop is already there.
    pub fn draw(&self, t: &Button, dpr: f32, back: &Soft, target: &wgpu::Texture, items: &[Item], paint: Paint) {
        let size = [target.width() as f32, target.height() as f32]; let tv = target.create_view(&Default::default());
        if items.is_empty() {
            let mut en = self.dev.create_command_encoder(&Default::default());
            if paint == Paint::Clear { en.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &tv, depth_slice: None, resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })], ..Default::default() }); }
            self.q.submit([en.finish()]); return;
        }
        let Some(part) = cut(items[0].clip, target) else { return };
        let (lw, lh) = items.iter().fold((1, 1), |m, i| (m.0.max(i.rect[2].ceil() as u32), m.1.max(i.rect[3].ceil() as u32)));
        let mut masks = Vec::new();
        let b: Vec<Btn> = items.iter().enumerate().map(|(n, i)| {
            let (s, e, d) = (&i.style, &t.text_shadow, &t.depth);
            let key = format!("{:?}|{lw}|{lh}|{}|{dpr}|{}|{}|{}|{}|{}", i.font, i.px, i.wrap, i.left, e.y, e.blur, i.label); let mut m = self.masks.borrow_mut();
            if m.len() > 120 { m.clear(); }
            masks.extend_from_slice(m.entry(key).or_insert_with(|| crate::text::label(i.font, i.label, lw, lh, i.px * dpr, t.font_weight, e.y * dpr, e.blur * dpr, i.wrap, i.left).into()));
            let mut ring = unit(t.focus_ring.color);
            if s.label[0] < 128.0 { ring[..3].copy_from_slice(&unit(s.label)[..3]); } // a white ring vanishes on light
            if let Some(m) = i.mark { ring = unit(m); } else if !i.focused { ring[3] = 0.0; }
            Btn { rect: i.rect, fill: unit(s.fill), border: unit(s.border), top: unit(s.top), bottom: unit(s.bottom), shadow: unit(s.shadow), label: unit(s.label), ring,
                a: [s.shadow_y, s.shadow_blur, dpr * s.scale, i.radius], b: [t.border_width, t.focus_ring.offset, t.focus_ring.width, s.text_shadow], c: [s.depth, n as f32, dpr, s.sink],
                d1: [d.bevel.min(d.bevel_max_ratio * i.rect[2].min(i.rect[3]) / dpr), d.ior, d.disp_exponent, d.center_mag],
                d2: [d.ca_k, d.fresnel_exp, d.fresnel_strength, d.back_reflect],
                d3: [d.light_angle_deg.to_radians().cos(), -d.light_angle_deg.to_radians().sin(), d.shadow.y, d.shadow.blur],
                itop: unit(d.inner_top.color), itop_g: [d.inner_top.y, d.inner_top.blur, d.inner_top.spread, d.specular_power],
                ibot: unit(d.inner_bottom.color), ibot_g: [d.inner_bottom.y, d.inner_bottom.blur, d.inner_bottom.spread, 0.0],
                catch: unit(d.catchlight), dshadow: unit(d.shadow.color), misc: { let a = i.art.code(); [i.opacity, a[0], a[1], a[2]] }, slab: [d.thickness, d.side_shade, d.bevel_shade, d.specular] }
        }).collect();
        // Every label is drawn centred on the largest button, so all buttons in one call must share a size.
        debug_assert!(items.iter().all(|i| i.rect[2..] == items[0].rect[2..]));
        let sb = self.dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&b), usage: wgpu::BufferUsages::STORAGE });
        let lt = self.dev.create_texture_with_data(&self.q, &wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: lw, height: lh, depth_or_array_layers: items.len() as u32 },
            mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rg8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[], texture_binding_view_dimension: None },
            wgpu::util::TextureDataOrder::LayerMajor, &masks);
        let lv = lt.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        let bg = self.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.btn.get_bind_group_layout(1), entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: sb.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&lv) }] });
        let mut en = self.dev.create_command_encoder(&Default::default());
        let mut pass = |v: &wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>, steps: &[(&wgpu::RenderPipeline, wgpu::BindGroup, bool)]| {
            let mut p = en.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: v, depth_slice: None, resolve_target: None,
                ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })], ..Default::default() });
            for (pipe, g, buttons) in steps { p.set_pipeline(pipe); p.set_bind_group(0, g, &[]);
                if *buttons { p.set_scissor_rect(part[0], part[1], part[2], part[3]); p.set_bind_group(1, &bg, &[]); p.draw(0..4, 0..items.len() as u32); } else { p.draw(0..3, 0..1); } }
        };
        let clear = wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT);
        let btn = (&self.btn, self.frame(t, dpr, size, &self.btn, [0.0; 2], 1.0, &back.soft), true);
        if paint == Paint::Backdrop { pass(&tv, clear, &[(&self.copy, self.frame(t, dpr, size, &self.copy, [0.0; 2], 1.0, &back.raw), false), btn]); }
        else { pass(&tv, if paint == Paint::Clear { clear } else { wgpu::LoadOp::Load }, &[btn]); }
        self.q.submit([en.finish()]);
    }
}
