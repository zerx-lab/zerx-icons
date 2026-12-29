mod all;

use std::{
    cell::RefCell,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{
    AssetSource, Context, DevicePixels, IntoElement, Modifiers, ParentElement, Render, Styled, SvgRenderer, SvgSize, TestAppContext,
    Window, div, point, px, size,
};

use crate::{
    BadgeTone, MotionIcon, ZerxAssets, ZerxBadge, ZerxColor, ZerxIcon, ZerxLine, ZerxLineMotion,
    element::Look,
    motion::{Phase, Playback, total},
};

const SIDE: i32 = 96;

fn look(icon: &MotionIcon) -> Look {
    Look { art: icon.still, badge: None, tone: BadgeTone::Mono, stroke_width: None }
}

/// BGRA 像素。
fn render(renderer: &SvgRenderer, svg: &str) -> Vec<u8> {
    let side = DevicePixels(SIDE);
    let svg = renderer.parse_svg(svg.as_bytes()).unwrap();
    let image = renderer.render_parsed(&svg, SvgSize::ExactSize(size(side, side))).unwrap();
    image.as_bytes(0).unwrap().to_vec()
}

/// 播放开始与结束的瞬间,部件拼出的图必须与静止图重合。
#[test]
fn parts_at_rest_match_the_still_icon() {
    let renderer = SvgRenderer::new(Arc::new(()));
    let ink = Some(0x1A2B_3CFF);
    let mut problems = Vec::new();
    for icon in all::ALL {
        let look = look(icon);
        let still = render(&renderer, &look.compose(ink, None));
        assert!(still.iter().any(|&byte| byte > 0), "{} 画不出来", icon.still.path);
        if icon.parts.is_empty() {
            continue;
        }
        let zeros = vec![0.0; icon.parts.len()];
        let moving = render(&renderer, &look.compose(ink, Some((icon.svg, icon.parts, &zeros))));
        // 合并过的轮廓与分开画的部件在接缝处有抗锯齿误差,只数差别明显的像素。
        let different = still.chunks(4).zip(moving.chunks(4)).filter(|(a, b)| a[3].abs_diff(b[3]) > 96).count();
        if different > 4 {
            problems.push(format!("{}: {different} 个像素", icon.still.path));
        }
        // 极限姿态也要能画。
        let ones = vec![1.0; icon.parts.len()];
        render(&renderer, &look.compose(ink, Some((icon.svg, icon.parts, &ones))));
    }
    assert!(problems.is_empty(), "静止帧不一致:\n{}", problems.join("\n"));
}

/// 半透明的文字色作用于整张图,部件重叠处不叠深。
#[test]
fn translucent_text_color_is_even() {
    let renderer = SvgRenderer::new(Arc::new(()));
    for icon in all::ALL.iter().filter(|icon| icon.still.mono) {
        let zeros = vec![0.0; icon.parts.len()];
        let frame = (!icon.parts.is_empty()).then_some((icon.svg, icon.parts, &zeros[..]));
        let pixels = render(&renderer, &look(icon).compose(Some(0x0000_0080), frame));
        let darkest = pixels.chunks(4).map(|pixel| pixel[3]).max().unwrap();
        assert!(darkest <= 0x81, "{}: {darkest}", icon.still.path);
    }
}

#[test]
fn hold_reverses_from_where_it_is() {
    let icon = ZerxLineMotion::Folder;
    let mut playback = Playback::default();
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    assert_eq!(playback.advance(&icon, false, false, at(0)), Phase::Still);
    assert_eq!(playback.advance(&icon, true, false, at(0)), Phase::Moving);
    playback.advance(&icon, true, false, at(60));
    let reached = playback.values[0];
    assert!(reached > 0.1 && reached < 0.9, "{reached}");
    // 中途离开:从当前位置退回,不跳变。
    assert_eq!(playback.advance(&icon, false, false, at(60)), Phase::Moving);
    assert!((playback.values[0] - reached).abs() < 1e-4);
    assert_eq!(playback.advance(&icon, false, false, at(60) + total(&icon)), Phase::Still);
    // 停住后一直保持,直到离开。
    playback.advance(&icon, true, false, at(2000));
    assert_eq!(playback.advance(&icon, true, false, at(9000)), Phase::Held);
    assert_eq!(playback.values[0], 1.0);
}

#[test]
fn one_shot_actions_play_once_and_reset_on_leave() {
    for icon in [ZerxLineMotion::FileDisc, ZerxLineMotion::FileCheck, ZerxLineMotion::FileApk] {
        let mut playback = Playback::default();
        let start = Instant::now();
        assert_eq!(playback.advance(&icon, true, false, start), Phase::Moving);
        assert_eq!(playback.advance(&icon, true, false, start + total(&icon)), Phase::Still);
        // 鼠标还停着,不重播。
        assert_eq!(playback.advance(&icon, true, false, start + total(&icon) * 3), Phase::Still);
        playback.advance(&icon, false, false, start + total(&icon) * 3);
        let again = start + total(&icon) * 4;
        assert_eq!(playback.advance(&icon, true, false, again), Phase::Moving);
        // 中途离开立即复位。
        assert_eq!(playback.advance(&icon, false, false, again + Duration::from_millis(50)), Phase::Still);
    }
}

#[test]
fn draw_hides_strokes_waiting_for_their_turn() {
    let icon = ZerxLineMotion::FileCheck;
    let mut playback = Playback::default();
    playback.advance(&icon, true, false, Instant::now());
    assert!(playback.values.iter().all(|&value| value == 1.0), "{:?}", playback.values);
}

#[test]
fn assets_serve_listed_icons_and_fall_back() {
    struct App;
    impl AssetSource for App {
        fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
            Ok((path == "logo.svg").then_some(b"logo".as_slice().into()))
        }
        fn list(&self, _: &str) -> gpui::Result<Vec<gpui::SharedString>> {
            Ok(vec!["logo.svg".into()])
        }
    }
    let assets = ZerxAssets::new(&[ZerxLine::Folder]).fallback(App);
    assert_eq!(assets.load(ZerxLine::Folder.path()).unwrap().as_deref(), Some(ZerxLine::Folder.svg.as_bytes()));
    assert_eq!(assets.load("logo.svg").unwrap().as_deref(), Some(b"logo".as_slice()));
    assert_eq!(assets.load(ZerxLine::File.path()).unwrap(), None);
    assert_eq!(assets.list("zerx/").unwrap(), ["logo.svg", "zerx/line/folder.svg"]);
}

thread_local! {
    static PHASES: RefCell<Vec<Phase>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn observe(phase: Phase) {
    PHASES.with_borrow_mut(|phases| phases.push(phase));
}

/// 左边是会动的图标,右边空着;`hover` 由外层控制。
struct Stage {
    hover: Option<bool>,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(ZerxIcon::animated("folder", ZerxLineMotion::Folder).size(px(48.0)).badge(ZerxBadge::Plus).label("新建文件夹").hover(self.hover))
            .child(ZerxLine::File)
            .child(ZerxIcon::new(ZerxColor::Folder).badge(ZerxBadge::Check).stroke_width(1.5))
    }
}

/// 移动鼠标,等 `wait` 过去,再重画一帧,返回那一帧的状态。
fn frame(cx: &mut gpui::VisualTestContext, x: f32, wait: u64) -> Phase {
    cx.simulate_mouse_move(point(px(x), px(24.0)), None, Modifiers::default());
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(wait));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    PHASES.with_borrow(|phases| *phases.last().unwrap())
}

#[gpui::test]
fn hovering_plays_and_leaving_returns(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Stage { hover: None });
    // 测试窗口的鼠标起初在左上角,正压着图标:先移开,等它退回。
    assert_eq!(frame(cx, 300.0, 1000), Phase::Still);
    assert_eq!(frame(cx, 24.0, 100), Phase::Moving);
    assert_eq!(frame(cx, 24.0, 1000), Phase::Held);
    assert_eq!(frame(cx, 300.0, 100), Phase::Moving);
    assert_eq!(frame(cx, 300.0, 1000), Phase::Still);
}

#[gpui::test]
fn reduced_motion_keeps_the_icon_still(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (_, cx) = cx.add_window_view(|_, _| Stage { hover: None });
    assert_eq!(frame(cx, 24.0, 100), Phase::Still);
}

#[gpui::test]
fn the_hover_option_overrides_the_mouse(cx: &mut TestAppContext) {
    let (stage, cx) = cx.add_window_view(|_, _| Stage { hover: Some(false) });
    assert_eq!(frame(cx, 24.0, 100), Phase::Still);
    stage.update(cx, |stage, cx| {
        stage.hover = Some(true);
        cx.notify();
    });
    assert_eq!(frame(cx, 300.0, 1000), Phase::Held);
}
