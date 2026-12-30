use std::ops::Range;

use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "breadcrumb",
    demos: &[
        ("basic", basic),
        ("with-icons", with_icons),
        ("long-step", long_step),
        ("step-dropdown", step_dropdown),
        ("open-on-click", open_on_click),
        ("collapsed", collapsed),
        ("collapse-on-overflow", collapse_on_overflow),
        ("expand-in-place", expand_in_place),
        ("custom-separator", custom_separator),
        ("framework-links", framework_links),
        ("playground", playground),
    ],
};

const HIDDEN: [&str; 3] = ["Workspace", "Projects", "Design system"];
const SECTIONS: [&str; 3] = ["Components", "Guides", "Design tokens"];
const LONG: &str = "Quarterly planning and roadmap review for the platform team";
const HOME_ICON: &[&str] = &["M4 11l8-7 8 7M6 10v10h12V10"];
const FOLDER_ICON: &[&str] =
    &["M4 7a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"];
const PAGE_ICON: &[&str] =
    &["M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18"];

/// 把一组名字做成菜单项。
fn items(names: &[&'static str], open_on_hover: bool) -> BreadcrumbMenu {
    names.iter().fold(
        BreadcrumbMenu::new().open_on_hover(open_on_hover),
        |menu, name| menu.item(*name),
    )
}

/// 在同级页面之间单选的一步。
fn section_step(
    section: &Entity<&'static str>,
    options: &[&'static str],
    open_on_hover: bool,
    cx: &App,
) -> BreadcrumbButton {
    let current = *section.read(cx);
    let menu = options.iter().fold(
        BreadcrumbMenu::new().open_on_hover(open_on_hover),
        |menu, &name| {
            let section = section.clone();
            menu.option(name, name == current, move |_, cx| {
                section.update(cx, |section, cx| {
                    *section = name;
                    cx.notify();
                })
            })
        },
    );
    BreadcrumbButton::new(current).menu(menu)
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Breadcrumb::new("basic")
        .child(BreadcrumbLink::new("Home"))
        .child(BreadcrumbLink::new("Docs"))
        .child(BreadcrumbPage::new("Breadcrumb"))
        .into_any_element()
}

pub fn with_icons(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Breadcrumb::new("with-icons")
        .child(
            BreadcrumbLink::new("")
                .aria_label("Home")
                .icon(Glyph::Custom(HOME_ICON)),
        )
        .child(BreadcrumbLink::new("Projects").icon(Glyph::Custom(FOLDER_ICON)))
        .child(BreadcrumbPage::new("Roadmap").icon(Glyph::Custom(PAGE_ICON)))
        .into_any_element()
}

pub fn long_step(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Breadcrumb::new("long-step")
        .child(BreadcrumbLink::new("Home"))
        .child(BreadcrumbLink::new(LONG))
        .child(BreadcrumbPage::new("Notes"))
        .into_any_element()
}

pub fn step_dropdown(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let section = window.use_keyed_state("step-dropdown-section", cx, |_, _| "Components");
    let options = ["Components", "Guides", "Design tokens", "Changelog"];
    Breadcrumb::new("step-dropdown")
        .child(BreadcrumbLink::new("Home"))
        .child(section_step(&section, &options, true, cx))
        .child(BreadcrumbPage::new("Breadcrumb"))
        .into_any_element()
}

pub fn open_on_click(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let section = window.use_keyed_state("open-on-click-section", cx, |_, _| "Components");
    Breadcrumb::new("open-on-click")
        .child(BreadcrumbLink::new("Home"))
        .child(
            BreadcrumbButton::ellipsis()
                .aria_label("Show 3 hidden steps")
                .tooltip("3 hidden steps")
                .menu(items(&HIDDEN, false)),
        )
        .child(section_step(&section, &SECTIONS, false, cx))
        .child(BreadcrumbPage::new("Breadcrumb"))
        .into_any_element()
}

pub fn collapsed(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Breadcrumb::new("collapsed")
        .child(BreadcrumbLink::new("Home"))
        .child(
            BreadcrumbButton::ellipsis()
                .aria_label("Show 3 hidden steps")
                .menu(items(&HIDDEN, true)),
        )
        .child(BreadcrumbLink::new("Components"))
        .child(BreadcrumbPage::new("Breadcrumb"))
        .into_any_element()
}

/// 拖动示例边框右侧的把手时携带的标记。
struct FrameResize;

pub fn collapse_on_overflow(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    const STEPS: [&str; 6] = [
        "Home",
        "Workspace",
        "Projects",
        "Design system",
        "Components",
        "Breadcrumb",
    ];
    const MIN: f32 = 200.0;
    const MAX: f32 = 560.0;

    let width = window.use_keyed_state("overflow-width", cx, |_, _| 420.0_f32);
    let focus = window.use_keyed_state("overflow-handle", cx, |_, cx| cx.focus_handle());
    let focus = focus.read(cx).clone().tab_stop(true);
    let current = *width.read(cx);
    let zx = cx.zx();
    let (border, neutral, ring) = (
        color(zx.colors().border),
        color(zx.colors().neutral),
        color(zx.colors().ring),
    );
    let radius = zx.radii().container;

    let resize = {
        let width = width.clone();
        move |next: f32, cx: &mut App| {
            width.update(cx, |width, cx| {
                *width = next.clamp(MIN, MAX);
                cx.notify();
            })
        }
    };
    let dragged = resize.clone();

    div()
        .relative()
        .w(px(current))
        .max_w_full()
        .py(px(12.))
        .pl(px(12.))
        .pr(px(20.))
        .border_1()
        .border_dashed()
        .border_color(border)
        .rounded(px(radius))
        .on_drag_move::<FrameResize>(move |event, _, cx| {
            dragged(
                f32::from(event.event.position.x - event.bounds.left()),
                cx,
            )
        })
        .child(
            Breadcrumb::new("collapse-on-overflow")
                .child(BreadcrumbLink::new(STEPS[0]))
                .children(STEPS[1..5].iter().map(|&name| BreadcrumbLink::new(name)))
                .child(BreadcrumbPage::new(STEPS[5]))
                .overflow(|hidden: Range<usize>| {
                    BreadcrumbButton::ellipsis()
                        .aria_label(format!("Show {} hidden steps", hidden.len()))
                        .menu(items(&STEPS[hidden], true))
                }),
        )
        .child(
            div()
                .id("overflow-resize")
                .absolute()
                .top_0()
                .bottom_0()
                .right(px(-6.))
                .w(px(12.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_col_resize()
                .role(Role::Splitter)
                .aria_label("Resize frame")
                .aria_numeric_value(current as f64)
                .aria_min_numeric_value(MIN as f64)
                .aria_max_numeric_value(MAX as f64)
                .track_focus(&focus)
                .on_key_down(move |event, _, cx| {
                    let step = match event.keystroke.key.as_str() {
                        "left" => -16.0,
                        "right" => 16.0,
                        _ => return,
                    };
                    cx.stop_propagation();
                    resize(current + step, cx);
                })
                .on_drag(FrameResize, |_, _, _, cx| cx.new(|_| Empty))
                .child(
                    div()
                        .w(px(4.))
                        .h(px(24.))
                        .rounded(px(2.))
                        .bg(if focus.is_focused(window) && window.last_input_was_keyboard() {
                            ring
                        } else {
                            neutral
                        }),
                ),
        )
        .into_any_element()
}

pub fn expand_in_place(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let expanded = window.use_keyed_state("expand-in-place", cx, |_, _| false);
    // 展开后焦点交给第一个露出来的链接。
    let first = window.use_keyed_state("expand-in-place-first", cx, |_, cx| cx.focus_handle());
    let first = first.read(cx).clone().tab_stop(true);
    let open = *expanded.read(cx);

    let mut path = Breadcrumb::new("expand-in-place-path").child(BreadcrumbLink::new("Home"));
    if open {
        path = path
            .child(BreadcrumbLink::new(HIDDEN[0]).track_focus(&first))
            .children(HIDDEN[1..].iter().map(|&name| BreadcrumbLink::new(name)));
    } else {
        let expanded = expanded.clone();
        let first = first.clone();
        path = path.child(
            BreadcrumbButton::ellipsis()
                .aria_label("Show 3 hidden steps")
                .on_click(move |window, cx| {
                    expanded.update(cx, |expanded, cx| {
                        *expanded = true;
                        cx.notify();
                    });
                    first.focus(window, cx);
                }),
        );
    }

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
        .child(
            path.child(BreadcrumbLink::new("Components"))
                .child(BreadcrumbPage::new("Breadcrumb")),
        )
        .child(
            Button::new("expand-in-place-collapse")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .label("Collapse path")
                .disabled(!open)
                .on_click(move |_, _, cx| {
                    expanded.update(cx, |expanded, cx| {
                        *expanded = false;
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

pub fn custom_separator(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Breadcrumb::new("custom-separator")
        .separator(BreadcrumbSeparator::Text("/".into()))
        .child(BreadcrumbLink::new("Home"))
        .child(BreadcrumbLink::new("Settings"))
        .child(BreadcrumbPage::new("Members"))
        .into_any_element()
}

pub fn framework_links(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    // 代替应用自己的路由:链接只把目标交给它。
    let route = window.use_keyed_state("framework-links", cx, |_, _| "/settings/members");
    let link = |label: &'static str, to: &'static str| {
        let route = route.clone();
        BreadcrumbLink::new(label).on_click(move |_, cx| {
            route.update(cx, |route, cx| {
                *route = to;
                cx.notify();
            })
        })
    };
    Breadcrumb::new("framework-links")
        .child(link("Home", "/"))
        .child(link("Settings", "/settings"))
        .child(BreadcrumbPage::new("Members"))
        .into_any_element()
}

pub fn playground(props: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    const NAMES: [&str; 6] = [
        "Home",
        "Workspace",
        "Projects",
        "Design system",
        "Components",
        "Breadcrumb",
    ];
    let count: usize = props["steps"]
        .as_str()
        .and_then(|steps| steps.parse().ok())
        .unwrap_or(6)
        .clamp(2, 6);
    let collapse = props["collapse"].as_str().unwrap_or("overflow");
    let reveal = props["reveal"].as_str().unwrap_or("menu");
    let slash = props["separator"] == "slash";
    let icons = props["icons"].as_bool().unwrap_or(false);
    let step_dropdown = props["stepDropdown"].as_bool().unwrap_or(true);
    let open_on_hover = props["openOnHover"].as_bool().unwrap_or(true);
    let long_name = props["longName"].as_bool().unwrap_or(false);

    // 换这三项时换一套状态,展开与测量从头来。
    let key = SharedString::from(format!("playground-{count}-{collapse}-{reveal}"));
    let expanded = window.use_keyed_state(ElementId::from(key.clone()), cx, |_, _| false);
    let sibling = window.use_keyed_state("playground-sibling", cx, |_, _| "Components");

    // 首页加上最后 count - 1 步。
    let mut path: Vec<&'static str> = std::iter::once(NAMES[0])
        .chain(NAMES[NAMES.len() - count + 1..].iter().copied())
        .collect();
    if long_name && count > 2 {
        path[count - 2] = LONG;
    }
    let is_expanded = *expanded.read(cx);
    let fixed = if !is_expanded && collapse == "always" {
        count.saturating_sub(3)
    } else {
        0
    };

    let ellipsis = {
        let path = path.clone();
        let expanded = expanded.clone();
        let expand = reveal == "expand";
        move |hidden: Range<usize>| {
            let button = BreadcrumbButton::ellipsis()
                .aria_label(format!("Show {} hidden steps", hidden.len()));
            if expand {
                return button.on_click(move |_, cx| {
                    expanded.update(cx, |expanded, cx| {
                        *expanded = true;
                        cx.notify();
                    })
                });
            }
            let menu = items(&path[hidden.clone()], open_on_hover);
            let button = if open_on_hover {
                button
            } else {
                button.tooltip(format!("{} hidden steps", hidden.len()))
            };
            button.menu(menu)
        }
    };

    let mut crumbs: Vec<BreadcrumbCrumb> = Vec::with_capacity(count);
    let with_icon = |link: BreadcrumbLink| {
        if icons {
            link.icon(Glyph::Custom(FOLDER_ICON))
        } else {
            link
        }
    };
    crumbs.push(with_icon(BreadcrumbLink::new(path[0])).into());
    if fixed > 0 {
        crumbs.push(ellipsis.clone()(1..fixed + 1).into());
    }
    for index in fixed + 1..count - 1 {
        let name = path[index];
        if step_dropdown && index == count - 2 {
            let mut button = section_step(&sibling, &SECTIONS, open_on_hover, cx);
            if name != "Components" {
                let menu = SECTIONS.iter().fold(
                    BreadcrumbMenu::new().open_on_hover(open_on_hover),
                    |menu, &option| {
                        let sibling = sibling.clone();
                        menu.option(option, option == *sibling.read(cx), move |_, cx| {
                            sibling.update(cx, |sibling, cx| {
                                *sibling = option;
                                cx.notify();
                            })
                        })
                    },
                );
                button = BreadcrumbButton::new(name).menu(menu);
            }
            if icons {
                button = button.icon(Glyph::Custom(FOLDER_ICON));
            }
            crumbs.push(button.into());
        } else {
            crumbs.push(with_icon(BreadcrumbLink::new(name)).into());
        }
    }
    let page = BreadcrumbPage::new(path[count - 1]);
    crumbs.push(
        if icons {
            page.icon(Glyph::Custom(FOLDER_ICON))
        } else {
            page
        }
        .into(),
    );

    let mut breadcrumb = Breadcrumb::new(ElementId::from(key)).children(crumbs);
    if slash {
        breadcrumb = breadcrumb.separator(BreadcrumbSeparator::Text("/".into()));
    }
    if collapse == "overflow" && !is_expanded {
        breadcrumb = breadcrumb.overflow(ellipsis);
    }
    div()
        .w(px(360.))
        .max_w_full()
        .child(breadcrumb)
        .into_any_element()
}
