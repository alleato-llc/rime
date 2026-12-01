//! A scrolling heat map: columns of levels over time, newest at the right,
//! coloured through a [`Gradient`]. Drawn on the GPU by a shader.
//!
//! Reach for it for anything that is a value per band per moment: an audio
//! spectrogram, a waterfall display, a per-core load history. The widget
//! knows nothing about frequency or sound: a column is levels from 0.0 to
//! 1.0, lowest row first, and the caller decides what the rows mean.
//!
//! The caller owns the data, as a [`History`] (a ring of columns), and
//! pushes columns into it as they come; [`spectrogram`] draws it. Only
//! columns pushed since the last frame go to the GPU, and scrolling moves no
//! data: the shader reads the ring from wherever its newest column is.
//!
//! It is drawn by a `shader` widget, which iced's software renderer
//! (tiny-skia) does not draw: there it is blank. Test it with
//! `rime::testing::render_on(Backend::Gpu, ...)`.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use iced::wgpu;
use iced::widget::shader;
use iced::{mouse, Element, Length, Rectangle};

/// The most rows or columns a history holds: the GPU's usual largest
/// texture side.
pub const MAX_SIDE: usize = 8192;

/// Columns of levels, a fixed number of rows each, the oldest dropped once
/// `capacity` are held.
#[derive(Debug)]
pub struct History {
    id: u64,
    ring: Arc<Mutex<Ring>>,
}

#[derive(Debug)]
struct Ring {
    rows: usize,
    capacity: usize,
    /// Column after column, a byte per level.
    data: Vec<u8>,
    /// Columns pushed, ever.
    written: u64,
}

impl History {
    /// An empty history of columns `rows` tall, holding the newest
    /// `capacity` (each kept between 1 and [`MAX_SIDE`]).
    pub fn new(rows: usize, capacity: usize) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let rows = rows.clamp(1, MAX_SIDE);
        let capacity = capacity.clamp(1, MAX_SIDE);
        History {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            ring: Arc::new(Mutex::new(Ring {
                rows,
                capacity,
                data: vec![0; rows * capacity],
                written: 0,
            })),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Ring> {
        self.ring.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn rows(&self) -> usize {
        self.lock().rows
    }

    pub fn capacity(&self) -> usize {
        self.lock().capacity
    }

    /// How many columns it holds.
    pub fn len(&self) -> usize {
        let ring = self.lock();
        ring.written.min(ring.capacity as u64) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Add a column, lowest row first, each level from 0.0 to 1.0 (outside
    /// that, clamped). A column of another height is stretched or squeezed
    /// to the history's rows.
    pub fn push(&mut self, levels: &[f32]) {
        let mut ring = self.lock();
        let rows = ring.rows;
        let at = (ring.written % ring.capacity as u64) as usize * rows;
        for r in 0..rows {
            let level = if levels.is_empty() {
                0.0
            } else {
                levels[r * levels.len() / rows]
            };
            let level = if level.is_nan() { 0.0 } else { level };
            ring.data[at + r] = (level.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        ring.written += 1;
    }

    /// The level at `row` of the column `back` columns before the newest
    /// (0 is the newest), as stored (to a 255th).
    pub fn level(&self, back: usize, row: usize) -> Option<f32> {
        let ring = self.lock();
        let held = ring.written.min(ring.capacity as u64) as usize;
        if back >= held || row >= ring.rows {
            return None;
        }
        let column = ((ring.written - 1 - back as u64) % ring.capacity as u64) as usize;
        Some(f32::from(ring.data[column * ring.rows + row]) / 255.0)
    }

    /// Forget every column.
    pub fn clear(&mut self) {
        let mut ring = self.lock();
        ring.data.fill(0);
        ring.written = 0;
    }
}

impl Default for History {
    /// 64 rows, 256 columns.
    fn default() -> Self {
        History::new(64, 256)
    }
}

/// A colour map: colours from the lowest level to the highest, evenly
/// spaced, blended between.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Gradient {
    stops: Vec<[u8; 3]>,
}

impl Gradient {
    /// A gradient through `stops` (sRGB), lowest first. Fewer than two
    /// stops make a flat map (black, if none).
    pub fn new(stops: Vec<[u8; 3]>) -> Self {
        Gradient { stops }
    }

    /// The colour for `level` (0.0 to 1.0), as the shader draws it.
    pub fn color(&self, level: f32) -> [u8; 3] {
        let i = (level.clamp(0.0, 1.0) * 255.0).round() as usize;
        let lut = self.lut();
        [lut[i * 4], lut[i * 4 + 1], lut[i * 4 + 2]]
    }

    /// 256 RGBA entries.
    fn lut(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(1024);
        for i in 0..256 {
            let rgb = match self.stops.len() {
                0 => [0, 0, 0],
                1 => self.stops[0],
                n => {
                    let t = i as f32 / 255.0 * (n - 1) as f32;
                    let k = (t.floor() as usize).min(n - 2);
                    let f = t - k as f32;
                    let (a, b) = (self.stops[k], self.stops[k + 1]);
                    let mix =
                        |x: u8, y: u8| (f32::from(x) * (1.0 - f) + f32::from(y) * f).round() as u8;
                    [mix(a[0], b[0]), mix(a[1], b[1]), mix(a[2], b[2])]
                }
            };
            out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
        out
    }

    /// matplotlib's magma, at six evenly spaced stops: black through
    /// purple and orange to pale yellow.
    pub fn magma() -> Self {
        Self::new(vec![
            [0x00, 0x00, 0x04],
            [0x3b, 0x0f, 0x70],
            [0x8c, 0x29, 0x81],
            [0xde, 0x49, 0x68],
            [0xfe, 0x9f, 0x6d],
            [0xfc, 0xfd, 0xbf],
        ])
    }

    /// matplotlib's inferno, at six evenly spaced stops.
    pub fn inferno() -> Self {
        Self::new(vec![
            [0x00, 0x00, 0x04],
            [0x42, 0x0a, 0x68],
            [0x93, 0x26, 0x67],
            [0xdd, 0x51, 0x3a],
            [0xfc, 0xa5, 0x0a],
            [0xfc, 0xff, 0xa4],
        ])
    }

    /// matplotlib's viridis, at six evenly spaced stops.
    pub fn viridis() -> Self {
        Self::new(vec![
            [0x44, 0x01, 0x54],
            [0x41, 0x44, 0x87],
            [0x2a, 0x78, 0x8e],
            [0x22, 0xa8, 0x84],
            [0x7a, 0xd1, 0x51],
            [0xfd, 0xe7, 0x25],
        ])
    }

    /// Black to white.
    pub fn grayscale() -> Self {
        Self::new(vec![[0, 0, 0], [255, 255, 255]])
    }
}

/// `history` drawn through `gradient`, filling the space it is given: one
/// column per `width / capacity`, the newest at the right edge, the lowest
/// row at the bottom. Where no column has been pushed yet is the gradient's
/// lowest colour.
pub fn spectrogram<'a, M: 'a>(history: &History, gradient: &Gradient) -> Element<'a, M> {
    shader(Program {
        id: history.id,
        ring: Arc::clone(&history.ring),
        lut: Arc::new(gradient.lut()),
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

struct Program {
    id: u64,
    ring: Arc<Mutex<Ring>>,
    lut: Arc<Vec<u8>>,
}

impl<M> shader::Program<M> for Program {
    type State = ();
    type Primitive = Primitive;

    fn draw(&self, _: &(), _: mouse::Cursor, _: Rectangle) -> Primitive {
        Primitive {
            id: self.id,
            ring: Arc::clone(&self.ring),
            lut: Arc::clone(&self.lut),
        }
    }
}

/// One frame's spectrogram: which history, and the colours.
pub struct Primitive {
    id: u64,
    ring: Arc<Mutex<Ring>>,
    lut: Arc<Vec<u8>>,
}

impl std::fmt::Debug for Primitive {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Primitive")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// The GPU side of every spectrogram on screen.
pub struct Pipeline {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    targets: HashMap<u64, Target>,
    used: HashSet<u64>,
    /// The colours' texture format: sRGB when the target is, so a stop's
    /// colour reaches the screen as given either way.
    lut_format: wgpu::TextureFormat,
}

/// One history's textures on the GPU.
struct Target {
    rows: usize,
    capacity: usize,
    levels: wgpu::Texture,
    lut: wgpu::Texture,
    lut_data: Arc<Vec<u8>>,
    uniforms: wgpu::Buffer,
    bind: wgpu::BindGroup,
    /// Columns uploaded, ever; `None` before the first upload.
    uploaded: Option<u64>,
}

const WGSL: &str = r#"
struct Uniforms { capacity: u32, rows: u32, head: u32, visible: u32 };
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var levels: texture_2d<f32>;
@group(0) @binding(2) var lut: texture_2d<f32>;

struct Out { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    // One triangle over the viewport, which iced sets to the widget's bounds.
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var o: Out;
    o.pos = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
    o.uv = p; // (0, 0) at the bottom left
    return o;
}

@fragment fn fs(o: Out) -> @location(0) vec4<f32> {
    // Columns counted back from the right edge: 0 is the newest.
    let back = min(u32(floor((1.0 - o.uv.x) * f32(u.capacity))), u.capacity - 1u);
    var level = 0.0;
    if (back < u.visible) {
        let column = (u.head + u.capacity - 1u - back) % u.capacity;
        let row = min(u32(floor(o.uv.y * f32(u.rows))), u.rows - 1u);
        level = textureLoad(levels, vec2<u32>(row, column), 0).r;
    }
    let i = min(u32(round(level * 255.0)), 255u);
    return textureLoad(lut, vec2<u32>(i, 0u), 0);
}
"#;

impl shader::Pipeline for Pipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rime.spectrogram"),
            source: wgpu::ShaderSource::Wgsl(WGSL.into()),
        });
        let texture = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rime.spectrogram"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                texture(1),
                texture(2),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("rime.spectrogram"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("rime.spectrogram"),
            layout: Some(&pipeline_layout),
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
        Pipeline {
            pipeline,
            layout,
            targets: HashMap::new(),
            used: HashSet::new(),
            lut_format: if format.is_srgb() {
                wgpu::TextureFormat::Rgba8UnormSrgb
            } else {
                wgpu::TextureFormat::Rgba8Unorm
            },
        }
    }

    /// A history not drawn since the last frame lets its textures go.
    fn trim(&mut self) {
        let used = std::mem::take(&mut self.used);
        self.targets.retain(|id, _| used.contains(id));
    }
}

impl Pipeline {
    fn target(
        &mut self,
        device: &wgpu::Device,
        id: u64,
        rows: usize,
        capacity: usize,
    ) -> &mut Target {
        let stale = self
            .targets
            .get(&id)
            .is_some_and(|t| (t.rows, t.capacity) != (rows, capacity));
        if stale {
            self.targets.remove(&id);
        }
        let layout = &self.layout;
        let lut_format = self.lut_format;
        self.targets.entry(id).or_insert_with(|| {
            let levels = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("rime.spectrogram.levels"),
                // A column per texture row, so a column uploads in one piece.
                size: wgpu::Extent3d {
                    width: rows as u32,
                    height: capacity as u32,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            // In the target's encoding: an sRGB target turns the linear
            // colour read from an sRGB texture back into the stop, and a
            // plain one writes the plain value through.
            let lut = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("rime.spectrogram.colors"),
                size: wgpu::Extent3d {
                    width: 256,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: lut_format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("rime.spectrogram.uniforms"),
                size: 16,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let levels_view = levels.create_view(&wgpu::TextureViewDescriptor::default());
            let lut_view = lut.create_view(&wgpu::TextureViewDescriptor::default());
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("rime.spectrogram"),
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniforms.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&levels_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&lut_view),
                    },
                ],
            });
            Target {
                rows,
                capacity,
                levels,
                lut,
                lut_data: Arc::new(Vec::new()),
                uniforms,
                bind,
                uploaded: None,
            }
        })
    }
}

impl shader::Primitive for Primitive {
    type Pipeline = Pipeline;

    fn prepare(
        &self,
        pipeline: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _bounds: &Rectangle,
        _viewport: &shader::Viewport,
    ) {
        let ring = self.ring.lock().unwrap_or_else(|e| e.into_inner());
        pipeline.used.insert(self.id);
        let target = pipeline.target(device, self.id, ring.rows, ring.capacity);
        let rows = ring.rows;
        let capacity = ring.capacity as u64;
        let column = |i: u64| -> (u32, &[u8]) {
            let at = (i % capacity) as usize;
            (at as u32, &ring.data[at * rows..(at + 1) * rows])
        };
        let write = |y: u32, height: u32, data: &[u8]| {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &target.levels,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: 0, y, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(rows as u32),
                    rows_per_image: Some(height),
                },
                wgpu::Extent3d {
                    width: rows as u32,
                    height,
                    depth_or_array_layers: 1,
                },
            );
        };
        match target.uploaded {
            // A few new columns: just those.
            Some(done) if ring.written >= done && ring.written - done < capacity => {
                for i in done..ring.written {
                    let (y, data) = column(i);
                    write(y, 1, data);
                }
            }
            // The first time, after a clear, or more than the ring holds:
            // all of it.
            _ => write(0, ring.capacity as u32, &ring.data),
        }
        target.uploaded = Some(ring.written);
        if !Arc::ptr_eq(&target.lut_data, &self.lut) && *target.lut_data != *self.lut {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &target.lut,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &self.lut,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(1024),
                    rows_per_image: Some(1),
                },
                wgpu::Extent3d {
                    width: 256,
                    height: 1,
                    depth_or_array_layers: 1,
                },
            );
        }
        target.lut_data = Arc::clone(&self.lut);
        let head = (ring.written % capacity) as u32;
        let visible = ring.written.min(capacity) as u32;
        let uniforms: Vec<u8> = [ring.capacity as u32, rows as u32, head, visible]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        queue.write_buffer(&target.uniforms, 0, &uniforms);
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        let Some(target) = pipeline.targets.get(&self.id) else {
            return true;
        };
        pass.set_pipeline(&pipeline.pipeline);
        pass.set_bind_group(0, &target.bind, &[]);
        pass.draw(0..3, 0..1);
        true
    }
}

#[cfg(test)]
#[path = "spectrogram_tests.rs"]
mod tests;
