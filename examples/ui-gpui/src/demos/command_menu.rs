use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "command-menu",
    demos: &[
        ("basic", basic),
        ("details", details),
        ("suggestions", suggestions),
        ("tabs", tabs),
        ("filters", filters),
        ("dialog", dialog),
        ("footer-hints", footer_hints),
        ("custom-rows", custom_rows),
        ("playground", playground),
    ],
};

const FILE: Glyph =
    Glyph::Custom(&["M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18"]);
const FOLDER: Glyph = Glyph::Custom(&[
    "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
]);
const SEARCH: Glyph =
    Glyph::Custom(&["M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20"]);
const USER: Glyph =
    Glyph::Custom(&["M12 5a3.5 3.5 0 1 1 0 7a3.5 3.5 0 1 1 0-7zM5 20a7 7 0 0 1 14 0"]);
const THEME: Glyph = Glyph::Custom(&["M12 4a8 8 0 1 1 0 16a8 8 0 1 1 0-16zM12 4v16"]);
const TRASH: Glyph = Glyph::Custom(&["M5 7h14M10 7V5h4v2M7 7l1 13h8l1-13"]);
const BRANCH: Glyph = Glyph::Custom(&["M7 5v14M7 15a8 8 0 0 0 10-8V5"]);

/// 内嵌面板的外观:表面、阴影、圆角、最大高由外层给。
fn panel(menu: impl IntoElement, cx: &App) -> Scoped {
    let level = surface_level() + 2;
    scoped(
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w_full()
            .max_w(px(520.))
            .max_h(px(360.))
            .rounded(px(cx.zx().radii().container))
            .overflow_hidden()
            .zx_surface(level, 3, cx)
            .child(menu),
    )
    .surface(level)
}

fn stage() -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(16.))
}

fn actions() -> [CommandMenuItem; 6] {
    let row = |value: &'static str, label: &'static str, icon: Glyph, group: &'static str| {
        CommandMenuItem::new(value, label).icon(icon).group(group)
    };
    [
        row("new-file", "New file", FILE, "Project"),
        row("new-folder", "New folder", FOLDER, "Project"),
        row("search", "Search files", SEARCH, "Project"),
        row("invite", "Invite teammate", USER, "Workspace"),
        row("toggle-theme", "Toggle theme", THEME, "Workspace"),
        row("delete", "Delete project", TRASH, "Workspace").destructive(true),
    ]
}

fn basics(id: &'static str) -> CommandMenu {
    CommandMenu::new(id)
        .items(actions())
        .child(CommandMenuInput::new())
        .child(CommandMenuList::new().empty("No matching action"))
        .child(CommandMenuFooter::new())
}

pub fn basic(_: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    stage().child(panel(basics("basic"), cx)).into_any_element()
}

pub fn details(_: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    let items = [
        CommandMenuItem::new("new", "New document")
            .description("Start from blank")
            .shortcut("mod+n")
            .icon(FILE),
        CommandMenuItem::new("open", "Open document")
            .description("Recent and shared")
            .shortcut("mod+o")
            .icon(FOLDER),
        CommandMenuItem::new("find", "Find in workspace")
            .description("Every page")
            .shortcut("mod+shift+f")
            .keywords(["search", "grep"])
            .icon(SEARCH),
        CommandMenuItem::new("theme", "Switch theme")
            .keywords(["dark", "light"])
            .icon(THEME),
        CommandMenuItem::new("export", "Export as PDF")
            .description("Needs a paid plan")
            .disabled(true)
            .icon(FILE),
    ];
    let menu = CommandMenu::new("details")
        .items(items)
        .child(CommandMenuInput::new())
        .child(CommandMenuList::new().empty("No matching action"))
        .child(CommandMenuFooter::new());
    stage().child(panel(menu, cx)).into_any_element()
}

pub fn suggestions(_: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    let menu = basics("suggestions")
        .suggestions(["search", "toggle-theme", "new-file"])
        .suggestions_label("Recent");
    stage().child(panel(menu, cx)).into_any_element()
}

fn state(
    key: &'static str,
    initial: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> Entity<SharedString> {
    window.use_keyed_state(key, cx, |_, _| SharedString::from(initial))
}

fn set(state: &Entity<SharedString>) -> impl Fn(&str, &mut Window, &mut App) + 'static {
    let state = state.clone();
    move |value, _, cx| {
        state.update(cx, |state, cx| {
            *state = SharedString::from(value.to_owned());
            cx.notify();
        });
    }
}

pub fn tabs(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let tab = state("tab", "all", window, cx);
    let current = tab.read(cx).clone();
    let items = [
        ("roadmap", "Roadmap.md", "Files", FILE),
        ("brand", "Brand assets", "Files", FOLDER),
        ("notes", "Meeting notes", "Files", FILE),
        ("ada", "Ada Okafor", "People", USER),
        ("ben", "Ben Ruiz", "People", USER),
    ]
    .into_iter()
    .filter(|(_, _, group, _)| current == "all" || group.to_lowercase() == *current)
    .map(|(value, label, group, icon)| {
        CommandMenuItem::new(value, label).group(group).icon(icon)
    });
    let menu = CommandMenu::new("tabs")
        .items(items)
        .child(CommandMenuInput::new().placeholder("Search files and people…"))
        .child(
            CommandMenuTabs::new([
                CommandMenuTab::new("all", "All"),
                CommandMenuTab::new("files", "Files"),
                CommandMenuTab::new("people", "People"),
            ])
            .value(current)
            .on_value_change(set(&tab)),
        )
        .child(CommandMenuList::new().empty("Nothing found"))
        .child(CommandMenuFooter::new());
    stage().child(panel(menu, cx)).into_any_element()
}

/// 筛选条里的 `Select`:无边框,宽度随内容。
fn filter(
    id: &'static str,
    label: &'static str,
    value: &Entity<SharedString>,
    options: &[(&'static str, &'static str)],
    cx: &App,
) -> Select {
    let set = set(value);
    Select::new(id)
        .value(value.read(cx).clone())
        .size(ZxSize::Compact)
        .on_value_change(set)
        .child(
            SelectTrigger::new()
                .variant(SelectVariant::Borderless)
                .aria_label(label)
                .min_w(px(0.)),
        )
        .child(
            SelectContent::new().children(
                options
                    .iter()
                    .map(|&(value, label)| SelectItem::new(value, label)),
            ),
        )
}

pub fn filters(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let kind = state("kind", "any", window, cx);
    let sort = state("sort", "recent", window, cx);
    let mut files = [
        ("roadmap", "Roadmap", "document", 2, FILE),
        ("brand", "Brand assets", "folder", 9, FOLDER),
        ("budget", "Budget", "document", 1, FILE),
        ("archive", "Archive", "folder", 30, FOLDER),
        ("onboarding", "Onboarding", "document", 5, FILE),
    ]
    .to_vec();
    let wanted = kind.read(cx).clone();
    files.retain(|file| wanted == "any" || file.2 == &*wanted);
    if *sort.read(cx) == "recent" {
        files.sort_by_key(|file| file.3);
    } else {
        files.sort_by_key(|file| file.1);
    }
    let menu = CommandMenu::new("filters")
        .items(
            files
                .into_iter()
                .map(|(value, label, _, _, icon)| CommandMenuItem::new(value, label).icon(icon)),
        )
        .child(CommandMenuInput::new().placeholder("Search files…"))
        .child(
            CommandMenuFilters::new()
                .child(filter(
                    "kind",
                    "Type",
                    &kind,
                    &[
                        ("any", "Any type"),
                        ("document", "Documents"),
                        ("folder", "Folders"),
                    ],
                    cx,
                ))
                .child(filter(
                    "sort",
                    "Sort by",
                    &sort,
                    &[("recent", "Last edited"), ("name", "Name")],
                    cx,
                )),
        )
        .child(CommandMenuList::new().empty("No matching file"))
        .child(CommandMenuFooter::new());
    stage().child(panel(menu, cx)).into_any_element()
}

fn opener(
    open: &Entity<bool>,
    text: &'static str,
    shortcut: impl Into<SharedString>,
) -> Button {
    let open = open.clone();
    Button::new("open")
        .variant(ButtonVariant::Secondary)
        .text(text)
        .shortcut(shortcut.into())
        .on_click(move |_, _, cx| {
            open.update(cx, |open, cx| {
                *open = true;
                cx.notify();
            });
        })
}

fn command_dialog(open: &Entity<bool>, shortcut: SharedString, cx: &App) -> CommandMenuDialog {
    let state = open.clone();
    CommandMenuDialog::new("dialog")
        .open(*open.read(cx))
        .shortcut(shortcut)
        .on_open_change(move |next, _, cx| {
            state.update(cx, |open, cx| {
                *open = next;
                cx.notify();
            });
        })
}

pub fn dialog(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let open = window.use_keyed_state("open", cx, |_, _| false);
    stage()
        .child(opener(&open, "Open command menu", "mod+p"))
        .child(command_dialog(&open, "mod+p".into(), cx).child(basics("menu")))
        .into_any_element()
}

pub fn footer_hints(_: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    let items = || {
        [
            CommandMenuItem::new("roadmap", "Roadmap")
                .action("Open document")
                .icon(FILE),
            CommandMenuItem::new("brand", "Brand assets")
                .action("Open folder")
                .icon(FOLDER),
            CommandMenuItem::new("ada", "Ada Okafor")
                .action("View profile")
                .icon(USER),
        ]
    };
    let defaults = CommandMenu::new("defaults")
        .items(items())
        .child(CommandMenuInput::new().placeholder("Default hints…"))
        .child(CommandMenuTabs::new([
            CommandMenuTab::new("all", "All"),
            CommandMenuTab::new("starred", "Starred"),
        ]))
        .child(CommandMenuList::new().empty("Nothing found"))
        .child(CommandMenuFooter::new());
    let custom = CommandMenu::new("custom")
        .items(items())
        .child(CommandMenuInput::new().placeholder("Custom hints…"))
        .child(CommandMenuList::new().empty("Nothing found"))
        .child(CommandMenuFooter::new().hints([
            ("Preview", "space"),
            ("Open in new tab", "mod+enter"),
        ]));
    stage()
        .child(panel(defaults, cx))
        .child(panel(custom, cx))
        .into_any_element()
}

pub fn custom_rows(_: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    let row = |value: &'static str, label: &'static str, when: &'static str| {
        CommandMenuItem::new(value, label)
            .description(when)
            .icon(BRANCH)
    };
    let menu = CommandMenu::new("branches")
        .items([
            row("main", "main", "2 hours ago").shortcut("mod+1"),
            row("release", "release/2.4", "Yesterday").shortcut("mod+2"),
            row("menu", "feature/command-menu", "3 days ago"),
            row("scroll", "fix/scroll-fade", "Last week"),
        ])
        .child(CommandMenuInput::new().placeholder("Switch branch…"))
        .child(
            CommandMenuList::new()
                .empty("No matching branch")
                .render_item(|item, cx| {
                    let when = item.description_text().map(str::to_owned);
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .font_family("monospace")
                                .child(item.label().to_owned()),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_color(color(cx.zx().colors().muted_foreground))
                                .children(when),
                        )
                }),
        )
        .child(CommandMenuFooter::new());
    stage().child(panel(menu, cx)).into_any_element()
}

pub fn playground(props: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let shortcut = SharedString::from(props["shortcut"].as_str().unwrap_or("mod+k").to_owned());
    let open = window.use_keyed_state("open", cx, |_, _| false);
    let tab = state("tab", "all", window, cx);
    let order = state("order", "default", window, cx);
    let tabbed = flag("tabs", true);
    let filtered = flag("filters", false);
    let current = tab.read(cx).clone();
    let by_name = filtered && *order.read(cx) == "name";

    // 内嵌面板和对话框各要一份。
    let menu = |id: &'static str, cx: &App| {
        let mut rows = [
            ("new-file", "New file", "In this project", Some("mod+n"), "Project", FILE),
            (
                "search",
                "Search files",
                "By name or content",
                Some("mod+shift+f"),
                "Project",
                SEARCH,
            ),
            ("invite", "Invite teammate", "By email", None, "Workspace", USER),
            (
                "theme",
                "Toggle theme",
                "Light or dark",
                Some("mod+shift+l"),
                "Workspace",
                THEME,
            ),
        ]
        .to_vec();
        rows.retain(|row| !tabbed || current == "all" || row.4.to_lowercase() == *current);
        if by_name {
            rows.sort_by_key(|row| row.1);
        }
        let items = rows.into_iter().map(|(value, label, about, keys, group, icon)| {
            let mut item = CommandMenuItem::new(value, label).group(group).icon(icon);
            if flag("descriptions", true) {
                item = item.description(about);
            }
            if flag("shortcuts", true)
                && let Some(keys) = keys
            {
                item = item.shortcut(keys);
            }
            item
        });
        let sort = || {
            filter(
                "order",
                "Sort by",
                &order,
                &[("default", "Default order"), ("name", "Name")],
                cx,
            )
        };
        let mut menu = CommandMenu::new(id)
            .items(items)
            .child(CommandMenuInput::new())
            .child(CommandMenuList::new().empty("No matching action"));
        if flag("suggestions", true) {
            menu = menu.suggestions(["search", "theme"]);
        }
        if tabbed {
            let mut tabs = CommandMenuTabs::new([
                CommandMenuTab::new("all", "All"),
                CommandMenuTab::new("project", "Project"),
                CommandMenuTab::new("workspace", "Workspace"),
            ])
            .value(current.clone())
            .on_value_change(set(&tab));
            if filtered {
                tabs = tabs.child(sort());
            }
            menu = menu.child(tabs);
        } else if filtered {
            menu = menu.child(CommandMenuFilters::new().child(sort()));
        }
        if flag("footer", true) {
            menu = menu.child(CommandMenuFooter::new());
        }
        menu
    };
    let inline = menu("inline", cx);
    let in_dialog = menu("menu", cx);
    stage()
        .child(panel(inline, cx))
        .child(opener(&open, "Open in a dialog", shortcut.clone()))
        .child(command_dialog(&open, shortcut, cx).child(in_dialog))
        .into_any_element()
}
