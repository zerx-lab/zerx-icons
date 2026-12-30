//! 原生入口:左侧列出全部示例,右侧显示选中的那个。

use gpui_kit::base::Button;
use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use crate::demos::{COMPONENTS, DemoFn};

pub fn run() {
    gpui_kit::application().run(|cx| {
        zerx_ui_gpui::init(cx);
        cx.open_window(WindowOptions::default(), |window, cx| {
            let view = cx.new(|_| Gallery { selected: 0 });
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx).font_family(SANS))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

fn entries() -> impl Iterator<Item = (&'static str, &'static str, DemoFn)> {
    COMPONENTS.iter().flat_map(|component| {
        component
            .demos
            .iter()
            .map(|&(demo, render)| (component.name, demo, render))
    })
}

struct Gallery {
    selected: usize,
}

impl Gallery {
    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        self.selected = index;
        cx.notify();
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        reset_wheel_areas(cx);
        let (component, demo, render) = entries()
            .nth(self.selected)
            .expect("the registry has at least one demo");
        // 各示例的状态互不串用。
        let content = window.with_id(component, |window| {
            window.with_id(demo, |window| render(Value::Null, window, cx))
        });
        let group = Group::new("nav", window, cx);
        let view = cx.entity();
        let sizes = resolve_size(None, cx).sizes();
        let radius = px(cx.zx().radii().item);
        let border = color(cx.zx().colors().border);
        let selected = self.selected;

        let list = group
            .container()
            .highlight(Highlight::new())
            .indicator(Indicator::fill())
            .on_gap_click(move |index, _, cx| view.update(cx, |this, cx| this.select(index, cx)))
            .flex()
            .flex_col()
            .children(entries().enumerate().map(|(index, (component, demo, _))| {
                let label = SharedString::from(format!("{component} / {demo}"));
                let row = Button::new(label.clone())
                    .flex()
                    .items_center()
                    .h(px(sizes.control))
                    .px(px(sizes.pad_row))
                    .rounded(radius)
                    .on_click(cx.listener(move |this, _, _, cx| this.select(index, cx)))
                    .child(text(label, TextRole::Body, cx));
                group.item(index, row).selected(index == selected)
            }));

        let toggle_label = if cx.zx().is_dark() {
            "Light theme"
        } else {
            "Dark theme"
        };
        let toggle = Button::new("theme")
            .flex()
            .items_center()
            .h(px(sizes.control))
            .px(px(sizes.pad_control))
            .rounded(px(cx.zx().radii().control))
            .border_1()
            .border_color(border)
            .on_click(|_, _, cx| {
                ZxTheme::update(cx, |theme| {
                    theme.mode = match theme.mode {
                        ThemeMode::Light => ThemeMode::Dark,
                        ThemeMode::Dark => ThemeMode::Light,
                    };
                });
            })
            .child(text(toggle_label, TextRole::Body, cx));

        crate::page(cx)
            .flex()
            .child(
                div()
                    .id("sidebar")
                    .flex_none()
                    .w(px(240.))
                    .h_full()
                    .p_2()
                    .overflow_y_scroll()
                    .border_r_1()
                    .border_color(border)
                    .child(list),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(content)
                    .child(div().absolute().top_4().right_4().child(toggle)),
            )
    }
}
