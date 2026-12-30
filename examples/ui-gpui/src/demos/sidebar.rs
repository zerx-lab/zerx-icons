use std::time::Duration;

use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::{MenuItem, *};

use super::Component;

pub const COMPONENT: Component = Component {
    name: "sidebar",
    demos: &[
        ("layout-sidebar", layout_sidebar),
        ("layout-floating", layout_floating),
        ("layout-inset", layout_inset),
        ("nesting", nesting),
        ("actions-and-badges", actions_and_badges),
        ("header-footer-vertical", header_footer_vertical),
        ("header-footer-horizontal", header_footer_horizontal),
        ("callout-inlines", callout_inlines),
        ("callout-banners", callout_banners),
        ("peek-hover", peek_hover),
        ("peek-click", peek_click),
        ("in-dialog", in_dialog),
        ("no-icon-rail", no_icon_rail),
        ("alignment", alignment),
        ("playground", playground),
    ],
};

const HOME: Glyph = Glyph::Custom(&["M4 11l8-7 8 7", "M6 10v10h12V10"]);
const INBOX: Glyph = Glyph::Custom(&["M4 13l3-8h10l3 8v6H4z", "M4 13h5l1.5 2.5h3L15 13h5"]);
const CALENDAR: Glyph = Glyph::Custom(&["M5 6h14v14H5z", "M5 10h14", "M9 4v4", "M15 4v4"]);
const CHART: Glyph = Glyph::Custom(&["M6 20v-8", "M12 20V5", "M18 20v-6"]);
const FOLDER: Glyph = Glyph::Custom(&["M4 6h5l2 2h9v11H4z"]);
const BOOK: Glyph = Glyph::Custom(&[
    "M5 5h5a2 2 0 0 1 2 2v12a2 2 0 0 0-2-2H5z",
    "M19 5h-5a2 2 0 0 0-2 2v12a2 2 0 0 1 2-2h5z",
]);
const USERS: Glyph = Glyph::Custom(&[
    "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7z",
    "M3 20c0-3.5 2.5-5.5 6-5.5s6 2 6 5.5",
    "M16 5a3 3 0 0 1 0 6",
    "M18 15c2 .8 3 2.5 3 5",
]);
const CARD: Glyph = Glyph::Custom(&["M4 6h16v12H4z", "M4 10h16"]);
const STAR: Glyph = Glyph::Custom(&["M12 4l2.4 5 5.6.8-4 3.9 1 5.5-5-2.7-5 2.7 1-5.5-4-3.9 5.6-.8z"]);
const SLIDERS: Glyph = Glyph::Custom(&[
    "M4 8h9",
    "M17 8h3",
    "M15 6v4",
    "M4 16h3",
    "M11 16h9",
    "M9 14v4",
]);

const WORKSPACES: [&str; 3] = ["Northwind", "Fabrikam", "Contoso"];
const DOCUMENTS: [&str; 4] = [
    "Product brief",
    "Research notes",
    "Launch plan",
    "Meeting minutes",
];

/// 预览框:高度固定,永远按桌面布局。
fn frame(id: impl Into<ElementId>) -> SidebarProvider {
    SidebarProvider::new(id)
        .mobile_breakpoint(px(0.))
        .h(px(560.))
        .overflow_hidden()
}

/// 放得下时居中,放不下时贴上边(同网页的 `place-items: safe center`)。
fn framed(provider: SidebarProvider) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(provider.flex_none().my_auto())
        .into_any_element()
}

/// 主区:顶栏里的开关按钮加几块占位内容。
fn page(title: impl Into<SharedString>, note: Option<&'static str>, cx: &App) -> SidebarInset {
    let colors = cx.zx().colors();
    let muted = color(colors.muted_foreground);
    let fill = color(colors.hover);
    let radius = px(cx.zx().radii().container);
    SidebarInset::new()
        .child(
            SidebarTopbar::new()
                .child(SidebarTrigger::new("trigger"))
                .child(title.into()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .px(px(16.))
                .pt(px(8.))
                .pb(px(16.))
                .children(note.map(|note| div().text_color(muted).child(note)))
                .children(
                    [88., 160., 120.]
                        .map(|height| div().flex_none().h(px(height)).rounded(radius).bg(fill)),
                ),
        )
}

/// 带状态的单选行:点了哪一行就选中哪一行。
fn select_row(
    current: &Entity<SharedString>,
    name: &'static str,
    cx: &App,
) -> SidebarMenuButton {
    let state = current.clone();
    SidebarMenuButton::new(name)
        .active(current.read(cx) == name)
        .on_click(move |_, cx| {
            state.update(cx, |current, cx| {
                *current = name.into();
                cx.notify();
            })
        })
}

fn current_page(initial: &'static str, window: &mut Window, cx: &mut App) -> Entity<SharedString> {
    window.use_keyed_state("current", cx, |_, _| SharedString::from(initial))
}

fn workspace(window: &mut Window, cx: &mut App) -> SidebarWorkspace {
    let name = window.use_keyed_state("workspace", cx, |_, _| WORKSPACES[0]);
    let current = *name.read(cx);
    let mut menu = DropdownContent::new();
    for item in WORKSPACES {
        let name = name.clone();
        menu = menu.child(MenuItem::new(item).checked(item == current).on_select(move |_, cx| {
            name.update(cx, |name, cx| {
                *name = item;
                cx.notify();
            })
        }));
    }
    SidebarWorkspace::new("workspace", current).menu(
        menu.child(DropdownSeparator::new())
            .child(MenuItem::new("new").label("New workspace")),
    )
}

fn user_row() -> SidebarMenu {
    SidebarMenu::new("user").child(SidebarMenuItem::new(
        SidebarMenuButton::new("Ada Lovelace")
            .avatar("AL")
            .trailing(Glyph::ChevronsUpDown)
            .menu(
                DropdownContent::new()
                    .side(Side::Top)
                    .side_offset(px(6.))
                    .child(MenuItem::new("account").label("Account"))
                    .child(MenuItem::new("billing").label("Billing"))
                    .child(MenuItem::new("notifications").label("Notifications"))
                    .child(DropdownSeparator::new())
                    .child(MenuItem::new("signout").label("Sign out")),
            ),
    ))
}

fn search_box() -> SidebarInput {
    SidebarInput::new("search")
        .placeholder("Search")
        .aria_label("Search")
        .search("mod+k")
}

/// 行尾动作的下拉菜单。
fn action_menu(items: [(&'static str, &'static str); 3]) -> DropdownContent {
    items.into_iter().fold(
        DropdownContent::new().width(px(240.)).side_offset(px(4.)),
        |menu, (value, label)| {
            menu.child(
                MenuItem::new(value)
                    .label(label)
                    .destructive(value == "delete"),
            )
        },
    )
}

fn document_group(icon: Glyph) -> SidebarGroup {
    SidebarGroup::new("documents")
        .label("Documents")
        .child(SidebarMenu::new("documents-menu").children(DOCUMENTS.iter().enumerate().map(
            |(index, &name)| {
                SidebarMenuItem::new(SidebarMenuButton::new(name).icon(icon).active(index == 0))
            },
        )))
}

/// 几个布局示例共用的应用侧栏。
fn app_sidebar(variant: SidebarVariant, window: &mut Window, cx: &mut App) -> Sidebar {
    let current = current_page("Home", window, cx);
    let pages = [
        ("Home", HOME, None),
        ("Inbox", INBOX, Some("12")),
        ("Calendar", CALENDAR, None),
        ("Analytics", CHART, None),
    ];
    let platform = SidebarMenu::new("pages").children(pages.map(|(name, icon, badge)| {
        let item = SidebarMenuItem::new(select_row(&current, name, cx).icon(icon));
        match badge {
            Some(badge) => item.badge(badge),
            None => item,
        }
    }));
    let projects = SidebarMenu::new("projects").children(
        [
            "Website redesign",
            "Mobile app",
            "Billing migration",
            "Customer research",
            "Quarterly planning",
        ]
        .map(|project| {
            SidebarMenuItem::new(select_row(&current, project, cx).icon(FOLDER))
                .action(
                    SidebarAction::new(format!("Options for {project}"), Glyph::Dots).menu(
                        action_menu([
                            ("rename", "Rename"),
                            ("share", "Share"),
                            ("delete", "Delete"),
                        ]),
                    ),
                )
                .show_on_hover(true)
        }),
    );
    Sidebar::new()
        .variant(variant)
        .child(
            SidebarHeader::new()
                .child(workspace(window, cx))
                .child(search_box()),
        )
        .child(
            SidebarContent::new("content")
                .child(
                    SidebarGroup::new("platform")
                        .label("Platform")
                        .child(platform),
                )
                .child(
                    SidebarGroup::new("projects-group")
                        .label("Projects")
                        .collapsible(true)
                        .action(SidebarAction::new("New project", Glyph::Plus))
                        .child(projects),
                ),
        )
        .child(SidebarFooter::new().child(user_row()))
}

fn layout(
    variant: SidebarVariant,
    note: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    framed(
        frame("layout")
            .sidebar(app_sidebar(variant, window, cx))
            .child(page("Home", Some(note), cx)),
    )
}

pub fn layout_sidebar(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    layout(
        SidebarVariant::Sidebar,
        "The sidebar is a column with a border, and the page sits beside it.",
        window,
        cx,
    )
}

pub fn layout_floating(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    layout(
        SidebarVariant::Floating,
        "The sidebar is a raised card floating over the page.",
        window,
        cx,
    )
}

pub fn layout_inset(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    layout(
        SidebarVariant::Inset,
        "The content is the card; the sidebar sits directly on the page.",
        window,
        cx,
    )
}

pub fn nesting(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let sections: [(&str, Glyph, &[&str]); 4] = [
        (
            "Getting started",
            BOOK,
            &["Installation", "Project structure", "Deployment"],
        ),
        (
            "Components",
            FOLDER,
            &["Accordion", "Breadcrumb", "Sidebar", "Toolbar"],
        ),
        ("Team", USERS, &["Members", "Roles", "Audit log"]),
        ("Billing", CARD, &["Plan", "Invoices", "Payment methods"]),
    ];
    let open = window.use_keyed_state("open", cx, |_, _| "Getting started");
    let current = current_page("Installation", window, cx);
    let opened = *open.read(cx);
    let selected = current.read(cx).clone();

    let menu = SidebarMenu::new("sections").children(sections.map(|(name, icon, pages)| {
        let expanded = opened == name;
        let open = open.clone();
        let button = SidebarMenuButton::new(name)
            .icon(icon)
            .expanded(expanded)
            .active(!expanded && pages.iter().any(|&page| selected == page))
            .on_click(move |_, cx| {
                open.update(cx, |open, cx| {
                    *open = if *open == name { "" } else { name };
                    cx.notify();
                })
            });
        SidebarMenuItem::new(button).sub(SidebarMenuSub::new().open(expanded).children(
            pages.iter().map(|&page| {
                let current = current.clone();
                SidebarMenuSubItem::new(
                    SidebarMenuSubButton::new(page)
                        .active(selected == page)
                        .on_click(move |_, cx| {
                            current.update(cx, |current, cx| {
                                *current = page.into();
                                cx.notify();
                            })
                        }),
                )
            }),
        ))
    }));

    framed(
        frame("nesting")
            .sidebar(
                Sidebar::new()
                    .child(SidebarHeader::new().child(workspace(window, cx)))
                    .child(
                        SidebarContent::new("content").child(
                            SidebarGroup::new("documentation")
                                .label("Documentation")
                                .child(menu),
                        ),
                    ),
            )
            .child(page(selected, None, cx)),
    )
}

pub fn actions_and_badges(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let current = current_page("Release notes for 4.0", window, cx);
    let selected = current.read(cx).clone();
    let queues = SidebarMenu::new("queues").children(
        [
            ("Assigned to me", INBOX, "4"),
            ("Mentions", USERS, "18"),
            ("Starred", STAR, "2"),
        ]
        .map(|(name, icon, count)| {
            SidebarMenuItem::new(select_row(&current, name, cx).icon(icon)).badge(count)
        }),
    );
    let threads = SidebarMenu::new("threads").children(
        [
            ("Release notes for 4.0", SidebarStatus::Unread),
            ("Onboarding checklist", SidebarStatus::Idle),
            ("Search latency regression", SidebarStatus::Unread),
            ("Design review", SidebarStatus::Idle),
        ]
        .map(|(name, status)| {
            let status = if selected == name {
                SidebarStatus::Active
            } else {
                status
            };
            SidebarMenuItem::new(select_row(&current, name, cx).active(false).status(status))
                .actions([
                    SidebarAction::new("Pin", Glyph::Pin),
                    SidebarAction::new("Resolve", Glyph::Check),
                    SidebarAction::new(format!("More for {name}"), Glyph::Dots).menu(action_menu([
                        ("rename", "Rename"),
                        ("mute", "Mute thread"),
                        ("delete", "Delete"),
                    ])),
                ])
                .show_on_hover(true)
        }),
    );

    framed(
        frame("actions")
            .sidebar(
                Sidebar::new()
                    .child(SidebarHeader::new().child(workspace(window, cx)))
                    .child(
                        SidebarContent::new("content")
                            .child(
                                SidebarGroup::new("queues-group")
                                    .label("Queues")
                                    .action(SidebarAction::new("Search queues", Glyph::Search))
                                    .child(queues),
                            )
                            .child(
                                SidebarGroup::new("threads-group")
                                    .label("Threads")
                                    .collapsible(true)
                                    .actions([
                                        SidebarAction::new("Filter threads", Glyph::Filter),
                                        SidebarAction::new("New thread", Glyph::Plus),
                                    ])
                                    .child(threads),
                            ),
                    ),
            )
            .child(page(selected, None, cx)),
    )
}

pub fn header_footer_vertical(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    framed(
        frame("vertical")
            .sidebar(
                Sidebar::new()
                    .child(
                        SidebarHeader::new()
                            .child(workspace(window, cx))
                            .child(search_box())
                            .child(SidebarMenu::new("new").child(SidebarMenuItem::new(
                                SidebarMenuButton::new("New document")
                                    .variant(SidebarButtonVariant::Outline)
                                    .icon(Glyph::Plus),
                            ))),
                    )
                    .child(SidebarContent::new("content").child(document_group(BOOK)))
                    .child(SidebarSeparator::new())
                    .child(
                        SidebarFooter::new()
                            .child(SidebarMenu::new("invite").child(SidebarMenuItem::new(
                                SidebarMenuButton::new("Invite people").icon(USERS),
                            )))
                            .child(user_row()),
                    ),
            )
            .child(page("Product brief", None, cx)),
    )
}

pub fn header_footer_horizontal(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let footer = SidebarFooter::new()
        .child(callouts(false, window, cx))
        .child(
            SidebarBar::new().child(user_row()).child(
                SidebarActions::new("footer-actions")
                    .child(SidebarAction::new("Invite people", USERS))
                    .child(SidebarAction::new("Favorites", STAR)),
            ),
        );
    framed(
        frame("horizontal")
            .sidebar(
                Sidebar::new()
                    .child(
                        SidebarHeader::new().child(
                            SidebarBar::new()
                                .child(workspace(window, cx))
                                .child(SidebarAction::new("Search", Glyph::Search))
                                .child(SidebarAction::new("New document", Glyph::Plus)),
                        ),
                    )
                    .child(SidebarContent::new("content").child(document_group(BOOK)))
                    .child(footer),
            )
            .child(page("Product brief", None, cx)),
    )
}

/// (值, 标题, 正文)。
const CALLOUTS: [(&str, &str, &str); 3] = [
    (
        "trial",
        "Trial ends Friday",
        "Add a card to keep your history.",
    ),
    ("invite", "Invite your team", "Three seats are still free."),
    (
        "update",
        "Version 4 is out",
        "Faster search and saved views.",
    ),
];

/// 提示卡堆叠;全部关掉后过一会儿补回来。
fn callouts(banner: bool, window: &mut Window, cx: &mut App) -> SidebarCallouts {
    let id = if banner { "banners" } else { "inlines" };
    let items = window.use_keyed_state(id, cx, |_, _| CALLOUTS.to_vec());
    let cards: Vec<_> = items
        .read(cx)
        .iter()
        .map(|&(value, title, body)| SidebarCallout::new(value, title, body))
        .collect();
    SidebarCallouts::new(id)
        .banner(banner)
        .children(cards)
        .on_dismiss(move |value, _, cx| {
            let empty = items.update(cx, |items, cx| {
                items.retain(|item| item.0 != value.as_ref());
                cx.notify();
                items.is_empty()
            });
            if empty {
                let items = items.downgrade();
                cx.spawn(async move |cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(1600))
                        .await;
                    items
                        .update(cx, |items, cx| {
                            *items = CALLOUTS.to_vec();
                            cx.notify();
                        })
                        .ok();
                })
                .detach();
            }
        })
}

fn callout_demo(
    banner: bool,
    second: (&'static str, Glyph),
    note: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let menu = SidebarMenu::new("pages")
        .child(SidebarMenuItem::new(
            SidebarMenuButton::new("Home").icon(HOME).active(true),
        ))
        .child(SidebarMenuItem::new(
            SidebarMenuButton::new(second.0).icon(second.1),
        ));
    let footer = SidebarFooter::new()
        .child(callouts(banner, window, cx))
        .child(user_row());
    framed(
        frame("callouts")
            .sidebar(
                Sidebar::new()
                    .child(SidebarHeader::new().child(workspace(window, cx)))
                    .child(SidebarContent::new("content").child(
                        SidebarGroup::new("platform").label("Platform").child(menu),
                    ))
                    .child(footer),
            )
            .child(page("Home", Some(note), cx)),
    )
}

pub fn callout_inlines(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    callout_demo(
        false,
        ("Analytics", CHART),
        "Hover the pile to fan it out. Dismiss a card and the next one moves up.",
        window,
        cx,
    )
}

pub fn callout_banners(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    callout_demo(
        true,
        ("Calendar", CALENDAR),
        "Dismiss a banner to promote the one behind it.",
        window,
        cx,
    )
}

pub fn peek_hover(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let note = "Drag the edge to resize. Click it or press [ to collapse, \
                then hover the edge to float the sidebar.";
    framed(
        frame("peek-hover")
            .peek(SidebarPeek::Hover)
            .sidebar(app_sidebar(SidebarVariant::Sidebar, window, cx))
            .child(page("Home", Some(note), cx)),
    )
}

pub fn peek_click(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let note = "Click the left edge to float the sidebar. \
                Press Escape or click outside to put it away.";
    framed(
        frame("peek-click")
            .peek(SidebarPeek::Click)
            .default_open(false)
            .sidebar(app_sidebar(SidebarVariant::Sidebar, window, cx))
            .child(page("Home", Some(note), cx)),
    )
}

/// 分区名、图标与两行设置。
const SETTINGS: [(&str, Glyph, [(&str, &str); 2]); 3] = [
    (
        "Profile",
        USERS,
        [
            ("Display name", "Ada Lovelace"),
            ("Email", "ada@northwind.dev"),
        ],
    ),
    (
        "Schedule",
        CALENDAR,
        [("Time zone", "Europe/London"), ("Week starts", "Monday")],
    ),
    (
        "Billing",
        CARD,
        [("Plan", "Team, 12 seats"), ("Next invoice", "1 February")],
    ),
];

pub fn in_dialog(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let section = window.use_keyed_state("section", cx, |_, _| 0usize);
    let current = *section.read(cx);
    let (name, _, rows) = SETTINGS[current];

    let viewport = window.viewport_size();
    let narrow = viewport.width < px(640.);
    let height = (viewport.height - px(64.)).min(px(640.));
    let colors = cx.zx().colors();
    let rail = color_alpha(colors.overlay, 0.03);
    let border = color(colors.border);
    let muted = color(colors.muted_foreground);
    let radius = px(cx.zx().radii().container);

    let aside = (!narrow).then(|| {
        let menu = SidebarMenu::new("sections").children(SETTINGS.iter().enumerate().map(
            |(index, &(name, icon, _))| {
                let section = section.clone();
                SidebarMenuItem::new(
                    SidebarMenuButton::new(name)
                        .icon(icon)
                        .active(index == current)
                        .on_click(move |_, cx| {
                            section.update(cx, |section, cx| {
                                *section = index;
                                cx.notify();
                            })
                        }),
                )
            },
        ));
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(rems(13.))
            .min_h_0()
            .bg(rail)
            .rounded_l(radius)
            .child(
                div()
                    .px(px(16.))
                    .pt(px(20.))
                    .pb(px(8.))
                    // 栏里的标题不抢导航。
                    .child(DialogTitle::new("Settings").zx_weight(Weight::Normal))
                    .child(
                        DialogDescription::new("Account settings for this workspace.")
                            .visually_hidden(true),
                    ),
            )
            .child(
                SidebarProvider::new("settings-nav")
                    .shortcut(None)
                    .mobile_breakpoint(px(0.))
                    .width(px(208.))
                    .flex_1()
                    .min_h_0()
                    .sidebar(
                        Sidebar::new()
                            .collapsible(SidebarCollapsible::None)
                            .bordered(false)
                            .child(
                                SidebarContent::new("content")
                                    .child(SidebarGroup::new("account").child(menu)),
                            ),
                    ),
            )
    });

    let header = div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(4.))
        .pl(px(24.))
        .pr(px(48.))
        .pt(px(20.))
        .pb(px(16.))
        .map(|header| {
            if narrow {
                let select = section.clone();
                header
                    .child(
                        DialogTitle::new("Settings")
                            .zx_weight(Weight::Normal)
                            .mb(px(8.)),
                    )
                    .child(
                        Select::new("section-select")
                            .value(name)
                            .on_value_change(move |value, _, cx| {
                                if let Some(index) = SETTINGS
                                    .iter()
                                    .position(|(name, ..)| *name == value)
                                {
                                    select.update(cx, |section, cx| {
                                        *section = index;
                                        cx.notify();
                                    });
                                }
                            })
                            .child(SelectTrigger::new().aria_label("Section"))
                            .child(SelectContent::new().children(
                                SETTINGS.map(|(name, ..)| SelectItem::new(name, name)),
                            )),
                    )
            } else {
                header.child(text(name, TextRole::Title, cx))
            }
        });

    let body = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .px(px(24.))
        .pb(px(24.))
        .children(rows.into_iter().enumerate().map(|(index, (label, value))| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(24.))
                .py(px(16.))
                .when(index == 0, |row| row.border_b_1().border_color(border))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .min_w_0()
                        .child(text(label, TextRole::Body, cx))
                        .child(text(value, TextRole::Caption, cx).text_color(muted)),
                )
                .child(
                    Button::new((label, index))
                        .variant(ButtonVariant::Secondary)
                        .text("Change"),
                )
        }));

    Dialog::new("settings")
        .child(
            DialogTrigger::new("trigger").as_child(true).child(
                Button::new("open")
                    .variant(ButtonVariant::Secondary)
                    .text("Open settings"),
            ),
        )
        .child(
            DialogContent::new()
                .size(DialogSize::Xl)
                .p(px(0.))
                .flex_row()
                .h(height)
                .overflow_hidden()
                .children(aside)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(header)
                        .child(body),
                ),
        )
        .into_any_element()
}

/// 前五步在图标栏上逐个找,后四步直接浮出完整侧栏。
const STEPS: usize = 9;
const STEP: Duration = Duration::from_millis(900);

pub fn no_icon_rail(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let items: [(&str, Glyph); 5] = [
        ("Home", HOME),
        ("Inbox", INBOX),
        ("Analytics", CHART),
        ("Documents", BOOK),
        ("Billing", CARD),
    ];
    let step = window.use_keyed_state("step", cx, |_, cx| {
        cx.spawn(async move |step, cx| {
            loop {
                cx.background_executor().timer(STEP).await;
                let advanced = step.update(cx, |step: &mut usize, cx| {
                    *step = (*step + 1) % STEPS;
                    cx.notify();
                });
                if advanced.is_err() {
                    break;
                }
            }
        })
        .detach();
        0usize
    });
    let step = *step.read(cx);
    let hunting = step < items.len();
    let muted = color(cx.zx().colors().muted_foreground);
    let radius = px(cx.zx().radii().container);
    let boxed = |child: AnyElement, cx: &App| {
        div()
            .h(px(300.))
            .overflow_hidden()
            .rounded(radius)
            .zx_surface(1, 2, cx)
            .child(child)
    };
    let caption = |text: &'static str| div().mb(px(8.)).text_color(muted).child(text);

    let rail = div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .w(px(52.))
        .h_full()
        .p(px(8.))
        .children(items.iter().enumerate().map(|(index, &(name, icon))| {
            Tooltip::new(("rail-tip", index))
                .content(name)
                .side(Side::Right)
                .open(step == index)
                .child(
                    Button::new(("rail", index))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Icon)
                        .label(name)
                        .active(step == index)
                        .child(glyph(icon)),
                )
        }));
    let peek = SidebarProvider::new("no-icon-rail")
        .mobile_breakpoint(px(0.))
        .open(!hunting)
        .shortcut(None)
        .width(px(176.))
        .h(px(300.))
        .overflow_hidden()
        .sidebar(
            Sidebar::new()
                .variant(SidebarVariant::Floating)
                .rail(false)
                .child(SidebarContent::new("content").child(
                    SidebarGroup::new("pages").child(SidebarMenu::new("menu").children(
                        items.map(|(name, icon)| {
                            SidebarMenuItem::new(
                                SidebarMenuButton::new(name)
                                    .icon(icon)
                                    .active(!hunting && name == "Billing"),
                            )
                        }),
                    )),
                )),
        )
        .child(SidebarInset::new());

    div()
        .flex()
        .gap(px(24.))
        .w_full()
        .h(px(380.))
        .p(px(16.))
        .zx_text(TextRole::Body, resolve_size(None, cx))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(caption("Icon rail: hover each icon until you find Billing."))
                .child(boxed(rail.into_any_element(), cx)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(caption("Peek: every name is there at once."))
                .child(boxed(peek.into_any_element(), cx)),
        )
        .into_any_element()
}

pub fn alignment(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let one = SidebarMenu::new("one")
        .child(
            SidebarMenuItem::new(SidebarMenuButton::new("Count").icon(INBOX)).badge("24"),
        )
        .child(
            SidebarMenuItem::new(SidebarMenuButton::new("Action").icon(FOLDER))
                .action(SidebarAction::new("Options", Glyph::Dots)),
        )
        .child(
            SidebarMenuItem::new(
                SidebarMenuButton::new("Children").icon(BOOK).expanded(true),
            )
            .sub(
                SidebarMenuSub::new()
                    .child(
                        SidebarMenuSubItem::new(
                            SidebarMenuSubButton::new("Sub page with count").active(true),
                        )
                        .badge("3"),
                    )
                    .child(
                        SidebarMenuSubItem::new(SidebarMenuSubButton::new("Sub page with action"))
                            .action(SidebarAction::new("Pin", Glyph::Pin)),
                    ),
            ),
        );
    let three = SidebarMenu::new("three")
        .child(
            SidebarMenuItem::new(SidebarMenuButton::new("Count and action").icon(STAR))
                .action(SidebarAction::new("Options", Glyph::Dots))
                .badge("7"),
        )
        .child(
            SidebarMenuItem::new(SidebarMenuButton::new("Three actions").icon(USERS)).actions([
                SidebarAction::new("Pin", Glyph::Pin),
                SidebarAction::new("Filter", Glyph::Filter),
                SidebarAction::new("Options", Glyph::Dots),
            ]),
        );
    let note = "Every trailing icon, from the header to the footer, lands on the same columns.";
    framed(
        frame("alignment")
            .sidebar(
                Sidebar::new()
                    .child(
                        SidebarHeader::new().child(
                            SidebarBar::new()
                                .child(workspace(window, cx))
                                .child(SidebarAction::new("Search", Glyph::Search))
                                .child(SidebarAction::new("New page", Glyph::Plus)),
                        ),
                    )
                    .child(
                        SidebarContent::new("content")
                            .child(
                                SidebarGroup::new("one-action")
                                    .label("One action")
                                    .collapsible(true)
                                    .action(SidebarAction::new("New page", Glyph::Plus))
                                    .child(one),
                            )
                            .child(
                                SidebarGroup::new("three-actions")
                                    .label("Three actions")
                                    .collapsible(true)
                                    .actions([
                                        SidebarAction::new("Filter", Glyph::Filter),
                                        SidebarAction::new("Display options", SLIDERS),
                                        SidebarAction::new("Add", Glyph::Plus),
                                    ])
                                    .child(three),
                            ),
                    )
                    .child(
                        SidebarFooter::new().child(
                            SidebarBar::new()
                                .child(user_row())
                                .child(SidebarAction::new("Preferences", SLIDERS)),
                        ),
                    ),
            )
            .child(page("Alignment", Some(note), cx)),
    )
}

/// 演练场行尾与分区的动作,按数量取前几个。
const ACTIONS: [(&str, Glyph); 3] = [
    ("Pin", Glyph::Pin),
    ("Filter", Glyph::Filter),
    ("More", Glyph::Dots),
];

fn row_actions(count: usize) -> impl Iterator<Item = SidebarAction> {
    ACTIONS
        .iter()
        .take(count)
        .map(|&(label, icon)| SidebarAction::new(label, icon))
}

pub fn playground(props: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let text = |key: &str, default: &'static str| {
        SharedString::from(props[key].as_str().unwrap_or(default).to_owned())
    };
    let count = |key: &str, default: usize| {
        props[key]
            .as_str()
            .and_then(|value| value.parse().ok())
            .unwrap_or(default)
    };
    let flag = |key: &str, default: bool| props[key].as_bool().unwrap_or(default);

    let variant = match text("variant", "inset").as_ref() {
        "sidebar" => SidebarVariant::Sidebar,
        "floating" => SidebarVariant::Floating,
        _ => SidebarVariant::Inset,
    };
    let side = if text("side", "left") == "right" {
        SidebarSide::Right
    } else {
        SidebarSide::Left
    };
    let peek = match text("peek", "none").as_ref() {
        "hover" => SidebarPeek::Hover,
        "click" => SidebarPeek::Click,
        _ => SidebarPeek::None,
    };
    let state = text("state", "opened");
    let loading = state == "loading";
    let threads = text("level1", "threads") != "menu";
    let level1_children = flag("level1Children", false);
    let level1_actions = count("level1Actions", 1);
    let level1_badges = flag("level1Badges", false);
    let level2_icon = flag("level2Icon", true);
    let level2_actions = count("level2Actions", 1);
    let level2_badges = flag("level2Badges", true);
    let section_actions = count("sectionActions", 1);
    let collapsible = flag("sectionsCollapsible", true);
    let current = current_page("Home", window, cx);
    let selected = current.read(cx).clone();

    let primary: Option<AnyElement> = match text("headerPrimary", "dropdown").as_ref() {
        "dropdown" => Some(workspace(window, cx).into_any_element()),
        // 没有菜单时是不可交互的标志行。
        "logo" => Some(SidebarWorkspace::new("logo", "Northwind").into_any_element()),
        _ => None,
    };
    let header_buttons: Vec<SidebarAction> = [("Search", Glyph::Search), ("New page", Glyph::Plus)]
        .into_iter()
        .take(count("headerActions", 1))
        .map(|(label, icon)| SidebarAction::new(label, icon))
        .collect();
    let header = if text("headerStack", "vertical") == "horizontal" {
        SidebarHeader::new().child(
            SidebarBar::new()
                .child(primary.unwrap_or_else(|| div().into_any_element()))
                .child(SidebarActions::new("header-actions").children(header_buttons)),
        )
    } else {
        let actions = (!header_buttons.is_empty())
            .then(|| SidebarActions::new("header-actions").children(header_buttons));
        SidebarHeader::new().children(primary).children(actions)
    };

    let sections: [(&str, [(&str, Glyph, SidebarStatus); 3]); 2] = [
        (
            "Workspace",
            [
                ("Home", HOME, SidebarStatus::Idle),
                ("Inbox", INBOX, SidebarStatus::Unread),
                ("Analytics", CHART, SidebarStatus::Idle),
            ],
        ),
        (
            "Projects",
            [
                ("Website redesign", FOLDER, SidebarStatus::Unread),
                ("Billing migration", FOLDER, SidebarStatus::Idle),
                ("Customer research", FOLDER, SidebarStatus::Idle),
            ],
        ),
    ];
    let mut content = SidebarContent::new("content");
    for (section, rows) in sections {
        let menu = SidebarMenu::new(section).children(rows.into_iter().enumerate().map(
            |(index, (name, icon, status))| {
                if loading {
                    return SidebarMenuItem::skeleton(!threads);
                }
                let state = current.clone();
                let mut button = SidebarMenuButton::new(name)
                    .active(selected == name)
                    .on_click(move |_, cx| {
                        state.update(cx, |current, cx| {
                            *current = name.into();
                            cx.notify();
                        })
                    });
                button = if threads {
                    button.status(status)
                } else {
                    button.icon(icon)
                };
                let nested = level1_children && index == 0;
                if nested {
                    button = button.expanded(true);
                }
                let mut item = SidebarMenuItem::new(button).actions(row_actions(level1_actions));
                if level1_badges {
                    item = item.badge((index * 3 + 2).to_string());
                }
                if nested {
                    item = item.sub(SidebarMenuSub::new().children(
                        ["Overview", "Activity"].into_iter().enumerate().map(|(child, leaf)| {
                            let path = SharedString::from(format!("{name}/{leaf}"));
                            let state = current.clone();
                            let mut button = SidebarMenuSubButton::new(leaf)
                                .active(selected == path)
                                .on_click(move |_, cx| {
                                    let path = path.clone();
                                    state.update(cx, |current, cx| {
                                        *current = path;
                                        cx.notify();
                                    })
                                });
                            if level2_icon {
                                button = button.icon(BOOK);
                            }
                            let mut item = SidebarMenuSubItem::new(button)
                                .actions(row_actions(level2_actions));
                            if level2_badges {
                                item = item.badge((child + 1).to_string());
                            }
                            item
                        }),
                    ));
                }
                item
            },
        ));
        let mut group = SidebarGroup::new(section)
            .label(section)
            .collapsible(collapsible)
            .child(menu);
        if section_actions == 1 {
            group = group.action(SidebarAction::new("Add", Glyph::Plus));
        } else if section_actions > 1 {
            group = group.actions(row_actions(section_actions));
        }
        content = content.child(group);
    }

    let footer_buttons: Vec<SidebarAction> = [("Invite people", USERS), ("Favorites", STAR)]
        .into_iter()
        .take(count("footerActions", 2))
        .map(|(label, icon)| SidebarAction::new(label, icon))
        .collect();
    let user = (text("footerPrimary", "dropdown") == "dropdown").then(user_row);
    let callout = text("footerCallout", "none");
    let mut footer = SidebarFooter::new();
    if callout != "none" {
        footer = footer.child(callouts(callout == "banner", window, cx));
    }
    footer = if text("footerStack", "horizontal") == "horizontal" {
        footer.child(
            SidebarBar::new()
                .child(user.map_or_else(
                    || div().into_any_element(),
                    IntoElement::into_any_element,
                ))
                .child(SidebarActions::new("footer-actions").children(footer_buttons)),
        )
    } else {
        let actions = (!footer_buttons.is_empty())
            .then(|| SidebarActions::new("footer-actions").children(footer_buttons));
        footer.children(actions).children(user)
    };

    framed(
        frame(SharedString::from(format!("playground-{state}")))
            .peek(peek)
            .default_open(state != "closed")
            .sidebar(
                Sidebar::new()
                    .side(side)
                    .variant(variant)
                    .child(header)
                    .child(content)
                    .child(footer),
            )
            .child(page(selected, None, cx)),
    )
}
