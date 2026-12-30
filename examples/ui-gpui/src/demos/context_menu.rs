use gpui_kit::{prelude::*, *};
use serde_json::Value;
// gpui 自己也有 `MenuItem`(系统菜单),这里显式引入本库的。
use zerx_ui_gpui::MenuItem;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "context-menu",
    demos: &[
        ("basic", basic),
        ("filter", filter),
        ("playground", playground),
    ],
};

fn top(menu: ContextMenu) -> AnyElement {
    div()
        .h_full()
        .max_w_full()
        .flex()
        .justify_center()
        .items_start()
        .child(menu)
        .into_any_element()
}

/// 虚线框里的右键区域。
fn area(cx: &App) -> ContextMenuTrigger {
    let colors = cx.zx().colors();
    ContextMenuTrigger::new("area")
        .w(px(320.))
        .max_w_full()
        .h(px(180.))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_dashed()
        .border_color(color(colors.border))
        .rounded(px(cx.zx().radii().container))
        .text_color(color(colors.muted_foreground))
        .text_size(px(13.))
        .child("Right-click here")
}

pub fn basic(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let bookmarks = window.use_keyed_state("bookmarks", cx, |_, _| true);
    let shown = *bookmarks.read(cx);
    top(ContextMenu::new("page")
        .child(area(cx))
        .content(
            ContextMenuContent::new()
                .width(px(224.))
                .child(MenuItem::new("back").label("Back").shortcut("mod+["))
                .child(
                    MenuItem::new("forward")
                        .label("Forward")
                        .shortcut("mod+]")
                        .disabled(true),
                )
                .child(MenuItem::new("reload").label("Reload").shortcut("mod+r"))
                .child(
                    DropdownSub::new()
                        .child(DropdownSubTrigger::new("more").label("More tools"))
                        .child(
                            DropdownSubContent::new()
                                .child(MenuItem::new("save").label("Save page as…"))
                                .child(MenuItem::new("shortcut").label("Create shortcut…"))
                                .child(MenuItem::new("devtools").label("Developer tools")),
                        ),
                )
                .child(DropdownSeparator::new())
                .child(
                    MenuItem::new("bookmarks")
                        .label("Show bookmarks")
                        .checked(shown)
                        .on_select(move |_, cx| {
                            bookmarks.update(cx, |shown, cx| {
                                *shown = !*shown;
                                cx.notify();
                            });
                        }),
                ),
        ))
}

pub fn filter(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let file = window.use_keyed_state("file", cx, |_, _| SharedString::default());
    let colors = cx.zx().colors();
    let (border, muted, hover) = (
        color(colors.border),
        color(colors.muted_foreground),
        color(colors.hover),
    );
    let radii = cx.zx().radii();
    let (container, item) = (radii.container, radii.item);
    let rows = ["brief.md", "budget.xlsx", "launch-plan.pdf", "logo.svg"].map(|name| {
        let file = file.clone();
        ContextMenuTrigger::new(name)
            .tab_stop(true)
            .p(px(8.))
            .rounded(px(item))
            .open_style(move |style| style.bg(hover))
            .on_open(move |_, cx| {
                file.update(cx, |file, cx| {
                    *file = name.into();
                    cx.notify();
                });
            })
            .child(name)
    });
    // 只有文件行打开菜单,标题不是触发区。
    let list = div()
        .flex()
        .flex_col()
        .w(px(280.))
        .max_w_full()
        .p(px(4.))
        .border_1()
        .border_color(border)
        .rounded(px(container))
        .text_size(px(13.))
        .child(
            div()
                .px(px(8.))
                .py(px(6.))
                .text_color(muted)
                .child("Only file rows open the menu"),
        )
        .children(rows);
    top(ContextMenu::new("files").child(list).content(
        ContextMenuContent::new()
            .width(px(192.))
            .child(MenuItem::new("open").label("Open"))
            .child(MenuItem::new("rename").label("Rename"))
            .child(MenuItem::new("duplicate").label("Duplicate").shortcut("mod+d"))
            .child(DropdownSeparator::new())
            .child(MenuItem::new("delete").label("Delete").destructive(true)),
    ))
}

pub fn playground(props: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    let disabled = props["disabled"].as_bool().unwrap_or(false);
    top(ContextMenu::new("playground")
        .disabled(disabled)
        .child(area(cx))
        .content(
            ContextMenuContent::new()
                .width(px(224.))
                .child(MenuItem::new("cut").label("Cut").shortcut("mod+x"))
                .child(MenuItem::new("copy").label("Copy").shortcut("mod+c"))
                .child(MenuItem::new("paste").label("Paste").shortcut("mod+v"))
                .child(DropdownSeparator::new())
                .child(MenuItem::new("delete").label("Delete").destructive(true)),
        ))
}
