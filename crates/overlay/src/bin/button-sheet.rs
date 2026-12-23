//! Renders every button state over a test image: button-sheet BACKGROUND.png OUT.png [--flat] [--dpr N]
//! m0/button_reference.html draws the same sheet with the article's CSS; m0/compare_button.py compares them.
use overlay::{button::*, render::*};
use wgpu::util::DeviceExt;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut t = glass_tokens::Tokens::parse(&std::fs::read_to_string("glass.tokens.toml").unwrap()).unwrap().button;
    if a.iter().any(|x| x == "--flat") { t.depth.amount = 0.0; t.depth.amount_pressed = 0.0; }
    let dpr: f32 = a.iter().position(|x| x == "--dpr").map_or(1.0, |i| a[i + 1].parse().unwrap());
    let mut r = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&a[1]).unwrap())).read_info().unwrap();
    let mut px = vec![0; r.output_buffer_size().unwrap()]; let i = r.next_frame(&mut px).unwrap();
    assert_eq!(i.color_type, png::ColorType::Rgba, "background must be RGBA");
    let mut d = wgpu::InstanceDescriptor::new_without_display_handle(); d.backends = wgpu::Backends::DX12;
    let ad = pollster::block_on(wgpu::Instance::new(d).request_adapter(&Default::default())).unwrap();
    let (dev, q) = pollster::block_on(ad.request_device(&Default::default())).unwrap();
    let g = Renderer::new(dev, q);
    let desc = |usage| wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: i.width, height: i.height, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
        dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage, view_formats: &[], texture_binding_view_dimension: None };
    let back = g.dev.create_texture_with_data(&g.q, &desc(wgpu::TextureUsages::TEXTURE_BINDING), Default::default(), &px);
    let out = g.canvas(i.width, i.height);
    let mut items = vec![];
    for (row, (y, back)) in [(40, Backdrop::Dark), (110, Backdrop::Dark), (220, Backdrop::Light), (290, Backdrop::Light), (400, Backdrop::Solid)].into_iter().enumerate() {
        let (kind, label) = if row % 2 == 0 { (Kind::Neutral, "Phụ đề") } else { (Kind::Primary, "Bật dịch") };
        for (col, st) in [State::Rest, State::Hover, State::Pressed, State::Rest, State::Disabled].into_iter().enumerate() {
            items.push(Item { focused: col == 3, ..Item::button(&t, [40.0 + 190.0 * col as f32, y as f32, 160.0, 46.0].map(|v| v * dpr), style(&t, kind, st, back, false), label) });
        }
    }
    let back = g.soften(&t, dpr, &back, None);
    g.draw(&t, dpr, &back, &out, &items, Paint::Backdrop);
    g.save(&out, std::path::Path::new(&a[2]));
    println!("{} buttons -> {}", items.len(), a[2]);
}
