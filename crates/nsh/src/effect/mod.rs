//! `effect_icon()`(TSX 的 `<EffectIcon>`):用 NSH 的 `Shader` 播放特效。
//!
//! 特效字符串由 compiler/emit/nsh-effects.ts 生成,格式写在那里;这里补上 uniform 与入口。

mod effects;
#[cfg(test)]
mod tests;

use std::{
    collections::{BTreeMap, HashMap},
    sync::{LazyLock, Mutex},
};

use nsh_core::{
    Color,
    prelude::*,
    shader::{Shader, UniformValue},
};

pub use effects::ZerxEffect;

const UNIFORMS: &str = "struct Uniforms { c1: vec3f, c2: vec3f, c3: vec3f, sound: vec3f, start: f32, speed: f32, lag: f32, level: f32, calm: f32, params: array<vec4f, 5> }\n";
/// 参数槽的总数,与 `Uniforms.params` 一致。
const SLOTS: usize = 20;
/// 空闲时放慢的比例。
const CALM_LAG: f32 = 0.7;
/// 特效返回预乘的颜色,`shade` 要直通的;末尾加半级噪声,大面积渐变才没有色带。
const TAIL: &str = "
fn shade(uv: vec2f) -> vec4f {
  let side = min(nsh.size.x, nsh.size.y);
  TIME = uniforms.start + nsh.time * uniforms.speed - uniforms.lag;
  LEVEL = uniforms.level;
  CALM = uniforms.calm;
  SOUND = uniforms.sound;
  P = uniforms.params;
  PX = 2.0 / (side * nsh.scale);
  DETAIL = smoothstep(20.0, 64.0, side);
  C1 = uniforms.c1;
  C2 = uniforms.c2;
  C3 = uniforms.c3;
  let c = stage((uv * 2.0 - 1.0) * nsh.size / side);
  let a = saturate(c.a);
  let grain = (hash(uv * nsh.size * nsh.scale) - 0.5) / 255.0;
  return vec4f(c.rgb / max(a, 0.0001) + grain, a);
}
";

/// The props of [`EffectIcon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EffectIconProps {
    /// 特效:`zerx-icons-nsh/effects` 的常量(Rust:`ZerxEffect::SpectrumOrb`)。
    pub effect: Prop<SharedString>,
    /// 宽高(点)。
    #[prop(default = 48.0)]
    pub size: Prop<f32>,
    /// 一到三种颜色,省略时用特效自己的。
    pub colors: Prop<Option<Vec<Color>>>,
    /// 活跃程度,0 到 1;变化会平滑过渡,可以直接接音量。
    #[prop(default = 0.5)]
    pub level: Prop<f32>,
    /// 播放速度。播放途中改变会跳帧。
    #[prop(default = 1.0)]
    pub speed: Prop<f32>,
    /// 停在当前这一帧。
    #[prop(default = false)]
    pub paused: Prop<bool>,
    /// 空闲:放慢、收敛并褪色。默认不空闲,即思考中。
    #[prop(default = false)]
    pub idle: Prop<bool>,
    /// 从空闲到思考中的时长(秒)。
    #[prop(default = 0.22)]
    pub activation: Prop<f32>,
    /// 从思考中回到空闲的时长(秒)。
    #[prop(default = 0.65)]
    pub settle: Prop<f32>,
    /// 低、中、高三个频段的音量,各 0 到 1:分别推动形变、流动与高光。应先自行平滑。
    pub sound: Prop<Option<Vec<f32>>>,
    /// 外观参数,如 `glass`、`refraction`、`deform` 与特效自己的参数;没写的用特效的默认值。名称见 docs/effects.md。
    pub params: Prop<Option<BTreeMap<String, f32>>>,
    /// 读屏念出的名称;省略即装饰性图形,对读屏隐藏。
    pub label: Prop<Option<SharedString>>,
}

/// 持续播放的特效。系统要求减少动态效果时停在有代表性的一帧;画不了着色器的环境里是一个纯色圆。
#[component]
pub fn EffectIcon(props: EffectIconProps) -> impl IntoElement {
    let level = animated_value(props.level.get_untracked());
    effect(move || {
        let target = props.level.get();
        if reduce_motion() {
            level.set(target);
        } else {
            level.timing(target, 160.0, Easing::Linear);
        }
    });
    let calm = animated_value(if props.idle.get_untracked() { 1.0 } else { 0.0 });
    effect(move || {
        let (target, seconds) = if props.idle.get() { (1.0, props.settle.get_untracked()) } else { (0.0, props.activation.get_untracked()) };
        if reduce_motion() {
            calm.set(target);
        } else {
            calm.timing(target, seconds * 1000.0, Easing::Linear);
        }
    });
    // 着色器的时钟不能变速,所以空闲时让一个滞后量匀速增长,恢复后停在原处:切换状态时画面不跳。
    let lag = animated_value(0.0);
    effect(move || {
        let lagging = props.idle.get() && !props.paused.get() && !reduce_motion();
        let rate = CALM_LAG * props.speed.get();
        lag.stop();
        if !lagging {
            return;
        }
        // 状态一变,这个 effect 重新运行,任务随之取消。
        spawn(async move {
            const HOUR: f32 = 3600.0;
            loop {
                let from = lag.value().await;
                if !lag.timing(from + rate * HOUR, HOUR * 1000.0, Easing::Linear).await {
                    break;
                }
            }
        });
    });
    let color = move |index: usize| {
        move || {
            let own = parse(&props.effect.get()).colors[index];
            props.colors.get().and_then(|list| list.get(index).or(list.last()).copied()).unwrap_or(own)
        }
    };
    let picture = when(shaders_available, move || {
        shader()
            .source(move || program(&props.effect.get()))
            .uniform("c1", color(0))
            .uniform("c2", color(1))
            .uniform("c3", color(2))
            .uniform("start", move || parse(&props.effect.get()).start)
            .uniform("speed", move || props.speed.get())
            .uniform("lag", &lag)
            .uniform("level", &level)
            .uniform("calm", &calm)
            .uniform("sound", move || {
                let bands = props.sound.get().unwrap_or_default();
                std::array::from_fn::<f32, 3, _>(|index| bands.get(index).copied().unwrap_or(0.0))
            })
            .uniform("params", move || {
                let given = props.params.get().unwrap_or_default();
                let slots = slots(&props.effect.get(), &given);
                slots.chunks(4).map(|slot| UniformValue::from([slot[0], slot[1], slot[2], slot[3]])).collect::<Vec<_>>()
            })
            .paused(move || props.paused.get() || reduce_motion())
            .size_full()
    })
    .otherwise(move || view().size_full().rounded_full().bg(color(1)));
    view()
        .size(move || px(props.size.get()))
        .flex_shrink_0()
        .accessible(move || props.label.get().is_some())
        .accessibility_elements_hidden(move || props.label.get().is_none())
        .role(AccessibilityRole::Image)
        .label(move || props.label.get().unwrap_or_default())
        .child(picture)
}

struct Source<'a> {
    start: f32,
    colors: [Color; 3],
    /// 按参数槽排好的「参数=默认值」。
    params: &'a str,
    body: &'a str,
}

fn parse(effect: &str) -> Source<'_> {
    let (head, rest) = effect.split_once('\n').expect("zerx-icons: 不是特效常量");
    let (params, body) = rest.split_once('\n').expect("zerx-icons: 特效缺参数");
    let mut fields = head.split(' ');
    let start = fields.next().and_then(|field| field.parse().ok()).expect("zerx-icons: 特效缺起始时刻");
    let colors = std::array::from_fn(|_| fields.next().and_then(Color::parse).expect("zerx-icons: 特效缺颜色"));
    Source { start, colors, params, body }
}

/// 各参数槽的值:`given` 里没有的用默认值。
fn slots(effect: &str, given: &BTreeMap<String, f32>) -> [f32; SLOTS] {
    let mut slots = [0.0; SLOTS];
    for (slot, field) in slots.iter_mut().zip(parse(effect).params.split(' ')) {
        let (name, value) = field.split_once('=').expect("zerx-icons: 特效参数缺默认值");
        *slot = given.get(name).copied().or_else(|| value.parse().ok()).expect("zerx-icons: 特效参数的默认值不是数字");
    }
    slots
}

/// 同一个特效全应用只编译一次。
fn program(effect: &str) -> Shader {
    static PROGRAMS: LazyLock<Mutex<HashMap<String, Shader>>> = LazyLock::new(Mutex::default);
    let body = parse(effect).body;
    let mut programs = PROGRAMS.lock().unwrap();
    if let Some(program) = programs.get(body) {
        return program.clone();
    }
    let program = Shader::compile(&[UNIFORMS, effects::PRELUDE, body, TAIL].concat()).expect("zerx-icons: 特效编译失败");
    programs.insert(body.to_owned(), program.clone());
    program
}
