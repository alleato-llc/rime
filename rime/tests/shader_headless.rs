//! Can iced's headless wgpu renderer draw a custom `shader` widget? A
//! shader that paints its left half red and its right half blue, inside a
//! padded white container, rendered with `ICED_TEST_BACKEND=wgpu` and read
//! back pixel by pixel.

#![cfg(feature = "testing")]

use iced::wgpu;
use iced::widget::{container, shader};
use iced::{mouse, Color, Element, Length, Rectangle, Size, Theme};
use rime::testing::{render_on, Backend};

#[derive(Debug)]
struct Halves;

#[derive(Debug)]
struct Prim;

struct Pipe {
    pipeline: wgpu::RenderPipeline,
}

const WGSL: &str = r#"
struct Out { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    // One triangle covering the viewport (which iced sets to the bounds).
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var o: Out;
    o.pos = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
    o.uv = p;
    return o;
}
@fragment fn fs(o: Out) -> @location(0) vec4<f32> {
    if (o.uv.x < 0.5) { return vec4<f32>(1.0, 0.0, 0.0, 1.0); }
    return vec4<f32>(0.0, 0.0, 1.0, 1.0);
}
"#;

impl shader::Pipeline for Pipe {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("halves"),
            source: wgpu::ShaderSource::Wgsl(WGSL.into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("halves"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                targets: &[Some(format.into())],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        Pipe { pipeline }
    }
}

impl shader::Primitive for Prim {
    type Pipeline = Pipe;
    fn prepare(
        &self,
        _: &mut Pipe,
        _: &wgpu::Device,
        _: &wgpu::Queue,
        _: &Rectangle,
        _: &shader::Viewport,
    ) {
    }
    fn draw(&self, pipe: &Pipe, pass: &mut wgpu::RenderPass<'_>) -> bool {
        pass.set_pipeline(&pipe.pipeline);
        pass.draw(0..3, 0..1);
        true
    }
}

impl<M> shader::Program<M> for Halves {
    type State = ();
    type Primitive = Prim;
    fn draw(&self, _: &(), _: mouse::Cursor, _: Rectangle) -> Prim {
        Prim
    }
}

#[test]
fn the_headless_wgpu_renderer_draws_a_custom_shader() {
    if !rime::testing::gpu_available() {
        eprintln!("skipping: no GPU adapter");
        return;
    }
    let view: Element<'_, ()> = container(shader(Halves).width(100).height(50))
        .padding(10)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| container::background(Color::WHITE))
        .into();
    let image = render_on(Backend::Gpu, view, &Theme::Light, Size::new(120.0, 70.0));
    // Logical pixels to the image's (it is rendered at the display scale).
    let scale = image.width / 120;
    let at = |x: u32, y: u32| {
        let (x, y) = (x * scale, y * scale);
        let i = ((y * image.width + x) * 4) as usize;
        image.pixels[i..i + 4].to_vec()
    };
    assert_eq!(at(3, 3), [255, 255, 255, 255], "the container's background");
    assert_eq!(
        at(115, 65),
        [255, 255, 255, 255],
        "the container's background"
    );
    assert_eq!(at(30, 35), [255, 0, 0, 255], "the shader's left half");
    assert_eq!(at(90, 35), [0, 0, 255, 255], "the shader's right half");
}
