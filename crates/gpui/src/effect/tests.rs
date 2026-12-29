use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

use gpui::{Context, IntoElement, ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window, div, px, rgb};

use super::{Clock, EffectIcon, Options, ZerxEffect, channels, effects::ALL, gpu, gpu::Frame};

const SIDE: u32 = 96;

fn options() -> Options {
    EffectIcon::new("test", ZerxEffect::SpectrumOrb).options
}

/// 起始时刻的一帧,48 点。
fn still(icon: EffectIcon) -> Frame {
    let Options { effect, colors, level, idle, sound, params, .. } = icon.options;
    Frame { effect, time: effect.still, level, calm: f32::from(idle), sound, params, colors, side: SIDE, points: 48.0 }
}

fn drawn(icon: EffectIcon) -> Vec<u8> {
    gpu::render(&still(icon), None).unwrap().0
}

/// 每个特效都能编译,主体画得出来,光晕在画布边缘前淡出;形变、外发光与玻璃罩开到最大时也一样。
#[test]
fn every_effect_draws_inside_its_canvas() {
    let mut target = None;
    let mut problems = Vec::new();
    for &effect in ALL {
        let icon = || EffectIcon::new("test", effect);
        let extreme = ["glass", "deform", "glow", "refraction", "dispersion", "lens", "rim"].into_iter().fold(icon().sound([1.0; 3]), |icon, name| icon.param(name, 1.0));
        for (level, icon) in [("0", icon().level(0.0)), ("1", icon().level(1.0)), ("最大", extreme)] {
            let frame = still(icon);
            let Some((pixels, used)) = gpu::render(&frame, target.take()) else {
                panic!("{} 没有画出来:没有可用的 GPU,或着色器没有通过编译", effect.name);
            };
            target = Some(used);
            let alpha = |x: u32, y: u32| pixels[((y * SIDE + x) * 4 + 3) as usize];
            let visible = pixels.chunks(4).filter(|pixel| pixel[3] > 64).count();
            let edge = (0..SIDE).flat_map(|i| [alpha(i, 0), alpha(i, SIDE - 1), alpha(0, i), alpha(SIDE - 1, i)]).max().unwrap();
            if visible < 100 || edge > 24 {
                problems.push(format!("{} level {level}: {visible} 个可见像素,边缘 alpha {edge}", effect.name));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// 通道次序:纯红的单色特效,读回的 BGRA 里红在第三位。
#[test]
fn pixels_are_straight_bgra() {
    let effect = ZerxEffect::DotRing;
    let frame = Frame { colors: [[1.0, 0.0, 0.0]; 3], ..still(EffectIcon::new("test", effect)) };
    let (pixels, _) = gpu::render(&frame, None).unwrap();
    let mut translucent = 0;
    for pixel in pixels.chunks(4).filter(|pixel| pixel[3] > 32) {
        assert!(pixel[0] < 8 && pixel[1] < 8 && pixel[2] > 247, "{pixel:?}");
        translucent += usize::from(pixel[3] < 200);
    }
    assert!(translucent > 0, "没有半透明像素,看不出是否直通");
}

/// 每个参数改动后画面都要有变化,否则就是没有接上。玻璃罩的参数只在开启时有效。
#[test]
fn every_param_changes_the_picture() {
    let mut problems = Vec::new();
    for &effect in ALL {
        for &(name, value) in effect.params {
            let other = match name {
                "glass" => 1.0 - value,
                _ if value > 0.5 => value * 0.5,
                _ => value + 0.4,
            };
            // 有的动作只在两次停顿之间看得见,所以再看稍后的一刻。
            let changes = [0.0, 0.45].into_iter().any(|later| {
                let [before, after] = [value, other].map(|value| {
                    let frame = still(EffectIcon::new("test", effect).level(0.8).param("glass", 1.0).param(name, value));
                    gpu::render(&Frame { time: frame.time + later, ..frame }, None).unwrap().0
                });
                before != after
            });
            if !changes {
                problems.push(format!("{}: {name}", effect.name));
            }
        }
    }
    assert!(problems.is_empty(), "没有作用的参数:\n{}", problems.join("\n"));
}

/// 空闲时褪色,声音让画面变化。
#[test]
fn state_and_sound_reach_the_shader() {
    let icon = || EffectIcon::new("test", ZerxEffect::SpectrumOrb);
    let vivid = |pixels: &[u8]| pixels.chunks(4).map(|pixel| u64::from(pixel[..3].iter().max().unwrap() - pixel[..3].iter().min().unwrap())).sum::<u64>();
    let thinking = drawn(icon());
    assert!(vivid(&drawn(icon().idle(true))) * 10 < vivid(&thinking) * 8);
    for band in 0..3 {
        assert_ne!(drawn(icon().sound(std::array::from_fn(|index| f32::from(index == band)))), thinking, "频段 {band}");
    }
}

#[test]
#[should_panic(expected = "没有参数 strand")]
fn unknown_params_are_rejected() {
    let _ = EffectIcon::new("test", ZerxEffect::SpectrumOrb).param("strand", 3.0);
}

#[test]
fn missing_colors_repeat_the_last_one() {
    let icon = |colors: &[u32]| EffectIcon::new("test", ZerxEffect::Bubble).colors(colors.iter().map(|&color| rgb(color))).options.colors.map(|color| color.map(|value| (value * 255.0).round() as u8));
    assert_eq!(icon(&[0xFF0000]), [[255, 0, 0]; 3]);
    assert_eq!(icon(&[0xFF0000, 0x00FF00]), [[255, 0, 0], [0, 255, 0], [0, 255, 0]]);
    assert_eq!(icon(&[0xFF0000, 0x00FF00, 0x0000FF, 0xFFFFFF]), [[255, 0, 0], [0, 255, 0], [0, 0, 255]]);
    assert_eq!(icon(&[]), ZerxEffect::Bubble.colors.map(|color| channels(rgb(color)).map(|value| (value * 255.0).round() as u8)));
}

#[test]
fn the_clock_never_jumps() {
    let start = Instant::now();
    let mut clock = Clock::new(options());
    let still = clock.time;
    clock.advance(options(), true, start);
    assert_eq!(clock.time, still);
    // 离开视口很久再回来。
    clock.advance(options(), true, start + Duration::from_secs(60));
    assert!((clock.time - still - 0.1).abs() < 1e-9);
    // 活跃度逐渐靠近,停住时立即到位。
    let loud = Options { level: 1.0, ..options() };
    clock.advance(loud, true, start + Duration::from_millis(60_050));
    assert!(clock.level > 0.6 && clock.level < 0.9, "{}", clock.level);
    let time = clock.time;
    clock.advance(loud, false, start + Duration::from_millis(60_100));
    assert_eq!((clock.time, clock.level), (time, 1.0));
    // 空闲按自己的时长到位,到位后放慢;恢复更快。
    let idle = Options { idle: true, settle: 0.2, activation: 0.05, ..loud };
    clock.advance(idle, true, start + Duration::from_millis(60_200));
    assert!((clock.calm - 0.5).abs() < 1e-3, "{}", clock.calm);
    clock.advance(idle, true, start + Duration::from_millis(60_300));
    let before = clock.time;
    clock.advance(idle, true, start + Duration::from_millis(60_400));
    assert!((clock.time - before - 0.03).abs() < 1e-6 && clock.calm == 1.0);
    clock.advance(Options { idle: false, ..idle }, true, start + Duration::from_millis(60_450));
    assert_eq!(clock.calm, 0.0);
    // 换特效后从它自己的起始时刻开始。
    let other = Options { effect: ZerxEffect::Bubble, ..loud };
    clock.advance(other, true, start + Duration::from_millis(60_500));
    assert_eq!(clock.time, ZerxEffect::Bubble.still);
}

thread_local! {
    static FRAMES: RefCell<Vec<Frame>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn observe(frame: Frame) {
    FRAMES.with_borrow_mut(|frames| frames.push(frame));
}

struct Stage {
    paused: bool,
    /// 上方留白,足够大时特效在可见区域之外。
    offset: f32,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().overflow_hidden().child(div().h(px(self.offset)).flex_shrink_0()).child(EffectIcon::new("orb", ZerxEffect::SpectrumOrb).paused(self.paused).label("思考中"))
    }
}

/// 过 50 毫秒重画一次,返回这期间画好的帧的时刻。时钟静止,所以每次至多一帧,而且一定会停下来。
fn step(cx: &mut VisualTestContext) -> Vec<f64> {
    cx.executor().advance_clock(Duration::from_millis(50));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    FRAMES.with_borrow_mut(|frames| frames.drain(..).map(|frame| frame.time - ZerxEffect::SpectrumOrb.still).collect())
}

#[gpui::test]
fn it_plays_until_paused_or_out_of_sight(cx: &mut TestAppContext) {
    let (stage, cx) = cx.add_window_view(|_, _| Stage { paused: false, offset: 0.0 });
    cx.run_until_parked();
    assert_eq!(FRAMES.with_borrow_mut(std::mem::take).len(), 1);
    let [first] = step(cx)[..] else { panic!("应当画一帧") };
    let [second] = step(cx)[..] else { panic!("应当画一帧") };
    assert!((first - 0.05).abs() < 1e-6 && (second - 0.1).abs() < 1e-6, "{first} {second}");

    stage.update(cx, |stage, cx| {
        stage.paused = true;
        cx.notify();
    });
    assert!(step(cx).is_empty());
    stage.update(cx, |stage, cx| {
        stage.paused = false;
        stage.offset = 5000.0;
        cx.notify();
    });
    assert!(step(cx).is_empty());
}

#[gpui::test]
fn reduced_motion_draws_only_the_still_frame(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (_, cx) = cx.add_window_view(|_, _| Stage { paused: false, offset: 0.0 });
    cx.run_until_parked();
    assert_eq!(FRAMES.with_borrow_mut(std::mem::take).iter().map(|frame| frame.time).collect::<Vec<_>>(), [ZerxEffect::SpectrumOrb.still]);
    assert!(step(cx).is_empty());
}
