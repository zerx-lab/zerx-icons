//! 用框架的渲染器画特效:一个 [`Node`] 是场景里的一次离屏绘制,画布大小与缩放由框架给出。

use std::{
    collections::HashMap,
    sync::Mutex,
};

use brayer::ui::{
    color::PremulRgba,
    gfx::{
        NodeEncode, NodeState, NodeUpload, RenderNode,
        gpu::{
            Bind, Bindings, Buffer, BufferDesc, BufferUses, Cull, Device, Entry, EntryKind, Format, Layout, LayoutDesc, Load, PassDesc, Pipeline,
            PipelineDesc, Stages, Texture, Topology, UNIFORM_ALIGN,
        },
    },
};

use super::{Effect, SLOTS, effects::PRELUDE};

const UNIFORMS: &str = "
struct Uniforms { c1: vec3f, time: f32, c2: vec3f, level: f32, c3: vec3f, side: f32, sound: vec3f, detail: f32, calm: f32, params: array<vec4f, 5> }
@group(0) @binding(0) var<uniform> uniforms: Uniforms;
";
/// 特效返回预乘的 RGBA,框架要的也是预乘。末尾加半级噪声,大面积渐变才没有色带。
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
  return vec4f(clamp(c.rgb + grain * a, vec3f(0.0), vec3f(a)), a);
}
";
const UNIFORM_SIZE: usize = (20 + SLOTS) * 4;

pub(super) fn source(effect: Effect) -> String {
    [UNIFORMS, PRELUDE, effect.wgsl, ENTRY].concat()
}

/// 一帧画面的全部输入,画布大小除外;相等的两帧画出来相同。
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
}

impl Frame {
    /// `side` 是设备像素,`points` 是点。
    fn uniforms(&self, side: u32, points: f32) -> [u8; UNIFORM_SIZE] {
        let [[r1, g1, b1], [r2, g2, b2], [r3, g3, b3]] = self.colors;
        let x = ((points - 20.0) / 44.0).clamp(0.0, 1.0);
        let detail = x * x * (3.0 - 2.0 * x);
        let [low, mid, high] = self.sound;
        let head = [r1, g1, b1, self.time as f32, r2, g2, b2, self.level, r3, g3, b3, side as f32, low, mid, high, detail, self.calm, 0.0, 0.0, 0.0];
        let mut bytes = [0; UNIFORM_SIZE];
        for (slot, value) in bytes.chunks_exact_mut(4).zip(head.into_iter().chain(self.params)) {
            slot.copy_from_slice(&value.to_ne_bytes());
        }
        bytes
    }
}

/// 一个元素在场景里的绘制。
#[derive(Debug, Default)]
pub(super) struct Node {
    /// 要画的一帧与它的版本;版本不变,框架就沿用上次的画面。
    shown: Mutex<(u64, Option<Frame>)>,
}

impl Node {
    pub(super) fn show(&self, frame: Frame) {
        let mut shown = self.shown.lock().unwrap();
        if shown.1 != Some(frame) {
            *shown = (shown.0 + 1, Some(frame));
        }
    }

    fn frame(&self) -> Option<Frame> {
        self.shown.lock().unwrap().1
    }
}

impl RenderNode for Node {
    fn version(&self) -> u64 {
        self.shown.lock().unwrap().0
    }

    fn prepare(&self, cx: &mut NodeUpload<'_>) {
        let Some(frame) = self.frame() else { return };
        let (device, format, render, px, scale) = (cx.device, cx.format, cx.render, cx.px, cx.scale);
        let cache = cx.state::<Cache>();
        let layout = cache.layout.get_or_insert_with(|| device.layout(&LayoutDesc { label: "zerx-icons effect", groups: &[&GROUP] }));
        cache.pipelines.entry(frame.effect.name).or_insert_with(|| pipeline(device, layout, format, frame.effect));
        let (uniforms, _) = cache.renders.entry(render).or_insert_with(|| {
            let buffer = device.buffer(&BufferDesc { label: "zerx-icons effect", size: UNIFORM_ALIGN, uses: BufferUses::UNIFORM }, None);
            let bindings = device.bindings(layout, 0, &[Bind::buffer(&buffer, 0, UNIFORM_SIZE as u64)]);
            (buffer, bindings)
        });
        device.write_buffer(uniforms, 0, &frame.uniforms(px[0], px[0] as f32 / scale));
    }

    fn encode(&self, cx: &mut NodeEncode<'_>, target: &Texture, _: [u32; 2]) {
        let Some((frame, cache)) = self.frame().zip(cx.state::<Cache>()) else { return };
        let ready = cache.pipelines.get(frame.effect.name).zip(cache.renders.get(&cx.render));
        let mut pass = cx.commands.pass(&PassDesc::new("zerx-icons effect", target, Load::Clear(PremulRgba([0.0; 4]))));
        if let Some((pipeline, (_, bindings))) = ready {
            pass.pipeline(pipeline);
            pass.bind(0, bindings, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

const GROUP: [Entry; 1] = [Entry { binding: 0, stages: Stages::Fragment, kind: EntryKind::Uniform { size: UNIFORM_SIZE as u64, dynamic: false } }];

fn pipeline(device: &Device, layout: &Layout, format: Format, effect: Effect) -> Pipeline {
    device.pipeline(&PipelineDesc {
        label: effect.name,
        layout,
        shader: &device.shader(effect.name, &source(effect)),
        vertex: "vertex_main",
        fragment: "fragment_main",
        constants: &[],
        buffers: &[],
        topology: Topology::Triangles,
        cull: Cull::None,
        format,
        blend: None,
        depth: None,
        samples: 1,
        alpha_to_coverage: false,
    })
}

/// 同一个渲染器里的全部特效共用。
#[derive(Debug, Default)]
struct Cache {
    layout: Option<Layout>,
    /// 同一个特效只编译一次。
    pipelines: HashMap<&'static str, Pipeline>,
    /// 每次绘制各自的 uniform,键是框架给的绘制编号。
    renders: HashMap<u64, (Buffer, Bindings)>,
}

impl NodeState for Cache {
    fn begin_frame(&mut self, _: u64, drawn: &dyn Fn(u64) -> Option<u64>) {
        self.renders.retain(|&render, _| drawn(render).is_some());
    }

    fn clear(&mut self) {
        self.renders.clear();
    }
}
