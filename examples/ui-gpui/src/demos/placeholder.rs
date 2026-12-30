//! 占位示例:用原语拼出来的列表和按钮。有了真正的组件就删掉。

use gpui_kit::base::Button;
use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "placeholder",
    demos: &[("basic", basic), ("playground", playground)],
};

pub fn basic(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    const ITEMS: [&str; 4] = ["Overview", "Activity", "Settings", "Billing"];
    let selected = window.use_keyed_state("selected", cx, |_, _| 0usize);
    let current = *selected.read(cx);
    let group = Group::new("list", window, cx);
    let sizes = resolve_size(None, cx).sizes();
    let radii = cx.zx().radii();

    let list = group
        .container()
        .highlight(Highlight::new())
        .indicator(Indicator::fill())
        .on_gap_click({
            let selected = selected.clone();
            move |index, _, cx| select(&selected, index, cx)
        })
        .flex()
        .flex_col()
        .w(px(220.))
        .p_1()
        .children(ITEMS.iter().enumerate().map(|(index, &label)| {
            let selected = selected.clone();
            let row = Button::new(label)
                .flex()
                .items_center()
                .h(px(sizes.control))
                .px(px(sizes.pad_row))
                .on_click(move |_, _, cx| select(&selected, index, cx))
                .child(text(label, TextRole::Body, cx));
            group.item(index, row).selected(index == current)
        }));

    popup_surface(div().rounded(px(radii.container)).child(list), cx).into_any_element()
}

fn select(selected: &Entity<usize>, index: usize, cx: &mut App) {
    selected.update(cx, |value, cx| {
        *value = index;
        cx.notify();
    });
}

pub fn playground(props: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    let label = SharedString::from(props["label"].as_str().unwrap_or("Press me").to_owned());
    let disabled = props["disabled"].as_bool().unwrap_or(false);
    let sizes = resolve_size(None, cx).sizes();
    let radius = px(cx.zx().radii().control);
    let colors = cx.zx().colors();
    let (fill, ink) = (color(colors.foreground), color(colors.background));
    let content = text(label, TextRole::Body, cx)
        .relative()
        .zx_weight(Weight::Semibold)
        .text_color(ink);

    press("press", move |pressed| {
        Button::new("button")
            .disabled(disabled)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .h(px(sizes.control))
            .px(px(sizes.pad_control))
            .when(disabled, |this| this.opacity(0.5))
            .child(pressed.surface().rounded(radius).bg(fill))
            .child(content)
    })
    .disabled(disabled)
    .into_any_element()
}
