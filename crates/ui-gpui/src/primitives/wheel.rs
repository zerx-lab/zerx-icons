//! 滚轮归属。web 上画布默认吞掉滚轮事件,嵌在页面里时页面就滚不动了;
//! 可滚动(或要响应滚轮)的区域每帧在这里登记,宿主按指针位置决定滚轮给应用还是给页面。
//! 只有调用过 [`reset_wheel_areas`] 的宿主才记录,其他应用里没有作用。

use gpui_kit::{
    App, Bounds, Global, IntoElement, Pixels, Point, ScrollHandle, Styled as _, canvas, px,
};

#[derive(Default)]
struct WheelAreas(Vec<Bounds<Pixels>>);

impl Global for WheelAreas {}

/// 根视图每次渲染开头调用,开启记录并清掉上一帧的登记。
pub fn reset_wheel_areas(cx: &mut App) {
    cx.default_global::<WheelAreas>().0.clear();
}

/// 绘制阶段调用:这一帧里 `bounds`(窗口坐标)内的滚轮归应用。
pub fn claim_wheel(bounds: Bounds<Pixels>, cx: &mut App) {
    // 宿主不清空时不能记,否则越积越多。
    if cx.has_global::<WheelAreas>() {
        cx.global_mut::<WheelAreas>().0.push(bounds);
    }
}

/// `position` 处的滚轮是否归应用。
pub fn wants_wheel(position: Point<Pixels>, cx: &App) -> bool {
    cx.try_global::<WheelAreas>()
        .is_some_and(|areas| areas.0.iter().any(|bounds| bounds.contains(&position)))
}

/// 和可滚动容器并排放在同一个 `relative()` 父元素里:内容超出时认领这块区域的滚轮。
pub fn wheel_area(handle: &ScrollHandle) -> impl IntoElement {
    let handle = handle.clone();
    canvas(
        |_, _, _| {},
        move |bounds, _, _, cx| {
            let max = handle.max_offset();
            if max.x > px(0.) || max.y > px(0.) {
                claim_wheel(bounds, cx);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
