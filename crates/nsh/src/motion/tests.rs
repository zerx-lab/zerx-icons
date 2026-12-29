//! 真实组件跑在无头引擎上:读出驱动各层变换的进度值(0 静止,1 动作的极限姿态)。

use std::{cell::RefCell, rc::Rc, time::Duration};

use nsh_core::{platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

use super::{ZerxLineMotion, ZerxSolidMotion, motion_icon};

/// 测试放进上下文,组件把它建出的进度值交过来。
#[derive(Clone, Default)]
struct Probe(Rc<RefCell<Vec<AnimatedValue>>>);

pub(super) fn observe(values: impl Iterator<Item = AnimatedValue>) {
    if let Some(Probe(list)) = use_context::<Probe>() {
        list.borrow_mut().extend(values);
    }
}

/// 按 `r` 把当前进度写到屏幕上。
fn stage(icon: &'static str, hover: Option<Signal<bool>>) -> impl IntoElement {
    let probe = Probe::default();
    provide_context(probe.clone());
    let read = signal(SharedString::default());
    on_key("r", move |_| {
        let values = probe.0.borrow().clone();
        spawn(async move {
            let mut text = "p".to_owned();
            for value in values {
                text.push_str(&format!(" {:.2}", value.value().await));
            }
            read.set(text.into());
        });
    });
    let icon = motion_icon().icon(icon).size(48.0).label("icon");
    view()
        .items_start()
        .child(match hover {
            Some(hover) => icon.hover(move || Some(hover.get())),
            None => icon,
        })
        .child(text("elsewhere"))
        .child(text(read))
}

#[component]
fn Folder() -> impl IntoElement {
    stage(ZerxLineMotion::Folder, None)
}

#[component]
fn Disc() -> impl IntoElement {
    stage(ZerxLineMotion::FileDisc, None)
}

#[component]
fn Check() -> impl IntoElement {
    stage(ZerxLineMotion::FileCheck, None)
}

/// 部件重叠的 solid:进度值依次是静止图的切换、各部件。
#[component]
fn SolidLock() -> impl IntoElement {
    stage(ZerxSolidMotion::FileLock, None)
}

#[component]
fn SolidTv() -> impl IntoElement {
    stage(ZerxSolidMotion::Tv, None)
}

/// 外层决定悬停状态,按 `h` 切换。
#[component]
fn Controlled() -> impl IntoElement {
    let hover = signal(false);
    on_key("h", move |_| hover.update(|on| *on = !*on));
    stage(ZerxLineMotion::Folder, Some(hover))
}

fn start<C: Component<Props = ()>>(reduce_motion: bool) -> Headless {
    // 桌面上根组件放在窗口里,和应用的声明方式一致。
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.environment.os = Os::MacOs;
    config.environment.reduce_motion = reduce_motion;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

/// 等动画走完(最长 800 ms)后读一次进度。
fn settled(app: &mut Headless, expected: &str) {
    app.wait(Duration::from_millis(1100)).unwrap();
    app.press_key("r").unwrap();
    app.wait_for(&format!("text:{expected}")).unwrap();
}

#[test]
fn hold_stays_while_hovered_and_returns_after() {
    let mut app = start::<Folder>(false);
    settled(&mut app, "p 0.00");
    app.hover("label:icon").unwrap();
    settled(&mut app, "p 1.00");
    app.hover("elsewhere").unwrap();
    settled(&mut app, "p 0.00");
}

#[test]
fn a_one_shot_action_plays_to_its_end_and_resets_on_leave() {
    let mut app = start::<Disc>(false);
    app.hover("label:icon").unwrap();
    // 转满一圈停在与静止重合的姿态。
    settled(&mut app, "p 1.00");
    app.hover("elsewhere").unwrap();
    settled(&mut app, "p 0.00");
}

#[test]
fn draw_ends_fully_drawn() {
    let mut app = start::<Check>(false);
    settled(&mut app, "p 0.00");
    app.hover("label:icon").unwrap();
    settled(&mut app, "p 0.00");
}

#[test]
fn an_overlapping_solid_shows_parts_only_while_moving() {
    let mut app = start::<SolidLock>(false);
    settled(&mut app, "/^p( 0\\.00)+$/");
    app.hover("label:icon").unwrap();
    settled(&mut app, "/^p( 1\\.00)+$/");
    // 部件退回原位后换回整图。
    app.hover("elsewhere").unwrap();
    settled(&mut app, "/^p( 0\\.00)+$/");
}

#[test]
fn an_overlapping_solid_swaps_back_after_a_one_shot_action() {
    let mut app = start::<SolidTv>(false);
    app.hover("label:icon").unwrap();
    // 鼠标还停在上面,动作播完就换回整图(部件层由上面的 hold 用例证明会换上去)。
    settled(&mut app, "/^p( 0\\.00)+$/");
}

#[test]
fn reduced_motion_keeps_the_icon_still() {
    let mut app = start::<Folder>(true);
    app.hover("label:icon").unwrap();
    settled(&mut app, "p 0.00");
}

#[test]
fn a_hover_prop_overrides_the_mouse() {
    let mut app = start::<Controlled>(false);
    app.hover("label:icon").unwrap();
    settled(&mut app, "p 0.00");
    app.hover("elsewhere").unwrap();
    app.press_key("h").unwrap();
    settled(&mut app, "p 1.00");
}
