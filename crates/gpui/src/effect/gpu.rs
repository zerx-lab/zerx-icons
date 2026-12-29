//! 用 wgpu 离屏画一帧特效并读回像素。这里的函数会阻塞,只在后台线程调用。

use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex, OnceLock, mpsc},
};

use super::{Effect, SLOTS, effects::PRELUDE};

const UNIFORMS: &str = "
struct Uniforms { c1: vec3f, time: f32, c2: vec3f, level: f32, c3: vec3f, side: f32, sound: vec3f, detail: f32, calm: f32, params: array<vec4f, 5> }
@group(0) @binding(0) var<uniform> uniforms: Uniforms;
";
/// 特效返回预乘的 RGBA,gpui 的图像要直通的 BGRA。末尾加半级噪声,大面积渐变才没有色带。
const ENTRY: &str = "
@vertex fn vertex_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
  return vec4f(select(-1.0, 3.0, index == 1u), select(-1.0, 3.0, index == 2u), 0.0, 1.0);
}
@fragment fn fragment_main(@builtin(position) position: vec4f) -> @location(0) vec4f {
  TIME = uniforms.time;
  LEVEL = uniforms.level;
  PX = 2.0 / uniforms.side;
  DETAIL = uniforms.detail;
  CALM = uniforms.calm;
  SOUND = uniforms.sound;
  P = uniforms.params;
  C1 = uniforms.c1;
  C2 = uniforms.c2;
  C3 = uniforms.c3;
  let c = stage(position.xy * PX - 1.0);
  let a = saturate(c.a);
  let grain = (hash(position.xy) - 0.5) / 255.0;
  return vec4f(c.rgb / max(a, 0.0001) + grain, a).bgra;
}
";
/// 通道次序由着色器换好,所以用处处可画的格式。
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const UNIFORM_SIZE: usize = (20 + SLOTS) * 4;

/// 一帧画面的全部输入;相等的两帧画出来相同。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Frame {
    pub(super) effect: Effect,
    /// 秒。用 `f64`,播放几天后每帧的增量也不会被舍入掉。
    pub(super) time: f64,
    pub(super) level: f32,
    pub(super) calm: f32,
    pub(super) sound: [f32; 3],
    pub(super) params: [f32; SLOTS],
    /// 0 到 1 的 sRGB。
    pub(super) colors: [[f32; 3]; 3],
    /// 边长,设备像素。
    pub(super) side: u32,
    /// 边长,点。
    pub(super) points: f32,
}

impl Frame {
    fn uniforms(&self) -> [u8; UNIFORM_SIZE] {
        let [[r1, g1, b1], [r2, g2, b2], [r3, g3, b3]] = self.colors;
        let x = ((self.points - 20.0) / 44.0).clamp(0.0, 1.0);
        let detail = x * x * (3.0 - 2.0 * x);
        let [low, mid, high] = self.sound;
        let head = [r1, g1, b1, self.time as f32, r2, g2, b2, self.level, r3, g3, b3, self.side as f32, low, mid, high, detail, self.calm, 0.0, 0.0, 0.0];
        let mut bytes = [0; UNIFORM_SIZE];
        for (slot, value) in bytes.chunks_exact_mut(4).zip(head.into_iter().chain(self.params)) {
            slot.copy_from_slice(&value.to_ne_bytes());
        }
        bytes
    }
}

/// 一个元素反复使用的纹理与缓冲。
pub(super) struct Target {
    side: u32,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    uniforms: wgpu::Buffer,
    group: wgpu::BindGroup,
    pixels: wgpu::Buffer,
}

/// 画一帧,返回 BGRA 像素。没有可用的 GPU 或着色器被驱动拒绝时返回 `None`,原因写入日志。
pub(super) fn render(frame: &Frame, target: Option<Target>) -> Option<(Vec<u8>, Target)> {
    static GPU: LazyLock<Option<Gpu>> = LazyLock::new(|| Gpu::open().inspect_err(|error| log::warn!("zerx-icons: 特效没有可用的 GPU:{error}")).ok());
    let gpu = GPU.as_ref()?;
    let pipeline = gpu.pipeline(frame.effect)?;
    let target = target.filter(|target| target.side == frame.side).unwrap_or_else(|| gpu.target(frame.side));
    let pixels = gpu.draw(&pipeline, frame, &target).inspect_err(|error| log::warn!("zerx-icons: {}: {error}", frame.effect.name)).ok()?;
    Some((pixels, target))
}

type Pipeline = Arc<OnceLock<Option<wgpu::RenderPipeline>>>;

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    layout: wgpu::BindGroupLayout,
    /// 同一个特效全应用只编译一次。
    pipelines: Mutex<HashMap<&'static str, Pipeline>>,
}

/// 依次尝试。次序同 NSH:Linux 的 Vulkan 驱动读回很慢,先用 OpenGL;Windows 上同时打开 Vulkan 很慢,先只用 Direct3D 12。
fn backends() -> &'static [wgpu::Backends] {
    const ALL: wgpu::Backends = wgpu::Backends::PRIMARY.union(wgpu::Backends::GL);
    if cfg!(target_os = "linux") {
        &[wgpu::Backends::GL, wgpu::Backends::PRIMARY]
    } else if cfg!(windows) {
        &[wgpu::Backends::DX12, ALL]
    } else {
        &[ALL]
    }
}

impl Gpu {
    fn open() -> Result<Self, String> {
        let mut failure = String::new();
        for &backends in backends() {
            match pollster::block_on(Self::open_on(backends)) {
                Ok(gpu) => return Ok(gpu),
                Err(error) => failure = error,
            }
        }
        Err(failure)
    }

    async fn open_on(backends: wgpu::Backends) -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            flags: wgpu::InstanceFlags::empty(),
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let options = wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::LowPower, ..Default::default() };
        let adapter = instance.request_adapter(&options).await.map_err(|error| error.to_string())?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("zerx-icons"),
                required_limits: wgpu::Limits {
                    // Direct3D 12 按这个数预留内存,默认值要几十 MB。
                    max_non_sampler_bindings: 65_536,
                    ..wgpu::Limits::downlevel_webgl2_defaults()
                },
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            })
            .await
            .map_err(|error| error.to_string())?;
        // 默认会 panic;一个装饰元素不该带走整个应用。
        device.on_uncaptured_error(Arc::new(|error: wgpu::Error| log::warn!("zerx-icons: {error}")));
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        Ok(Self { device, queue, layout, pipelines: Mutex::default() })
    }

    fn pipeline(&self, effect: Effect) -> Option<wgpu::RenderPipeline> {
        let slot = self.pipelines.lock().unwrap().entry(effect.name).or_default().clone();
        slot.get_or_init(|| self.compile(effect).inspect_err(|error| log::warn!("zerx-icons: {}: {error}", effect.name)).ok()).clone()
    }

    fn compile(&self, effect: Effect) -> Result<wgpu::RenderPipeline, wgpu::Error> {
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let module = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(effect.name),
            source: wgpu::ShaderSource::Wgsl([UNIFORMS, PRELUDE, effect.wgsl, ENTRY].concat().into()),
        });
        let layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&self.layout)],
            immediate_size: 0,
        });
        let pipeline = self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(effect.name),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vertex_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fragment_main"),
                compilation_options: Default::default(),
                targets: &[Some(FORMAT.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        match pollster::block_on(scope.pop()) {
            Some(error) => Err(error),
            None => Ok(pipeline),
        }
    }

    fn target(&self, side: u32) -> Target {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: extent(side),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let buffer = |size, usage| self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
        let uniforms = buffer(UNIFORM_SIZE as u64, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        Target {
            side,
            view: texture.create_view(&Default::default()),
            texture,
            group: self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &self.layout,
                entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() }],
            }),
            uniforms,
            pixels: buffer(u64::from(stride(side)) * u64::from(side), wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ),
        }
    }

    fn draw(&self, pipeline: &wgpu::RenderPipeline, frame: &Frame, target: &Target) -> Result<Vec<u8>, String> {
        self.queue.write_buffer(&target.uniforms, 0, &frame.uniforms());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &target.group, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            target.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &target.pixels,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(stride(frame.side)), rows_per_image: None },
            },
            extent(frame.side),
        );
        let submission = self.queue.submit([encoder.finish()]);

        let (send, mapped) = mpsc::channel();
        target.pixels.map_async(wgpu::MapMode::Read, .., move |result| {
            let _ = send.send(result);
        });
        self.device
            .poll(wgpu::PollType::Wait { submission_index: submission, timeout: None })
            .map_err(|error| error.to_string())?;
        mapped.recv().map_err(|error| error.to_string())?.map_err(|error| error.to_string())?;
        let row = frame.side as usize * 4;
        let mut pixels = Vec::with_capacity(row * frame.side as usize);
        {
            let padded = target.pixels.get_mapped_range(..).map_err(|error| error.to_string())?;
            for line in padded.chunks_exact(stride(frame.side) as usize) {
                pixels.extend_from_slice(&line[..row]);
            }
        }
        target.pixels.unmap();
        Ok(pixels)
    }
}

fn extent(side: u32) -> wgpu::Extent3d {
    wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 }
}

/// 读回缓冲每行的字节数,须按 256 对齐。
fn stride(side: u32) -> u32 {
    (side * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
}
