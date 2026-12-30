use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::MenuItem;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "toolbar",
    demos: &[
        ("basic", basic),
        ("text-and-menus", text_and_menus),
        ("vertical", vertical),
        ("ghost", ghost),
        ("disabled", disabled),
        ("playground", playground),
    ],
};

const UNDO: &[&str] = &["M8 5L4 9l4 4M4 9h10.5a5.5 5.5 0 0 1 0 11H11"];
const REDO: &[&str] = &["M16 5l4 4-4 4M20 9H9.5a5.5 5.5 0 0 0 0 11H13"];
const BOLD: &[&str] = &["M7 5h6a3.5 3.5 0 0 1 0 7H7zM7 12h7a3.5 3.5 0 0 1 0 7H7z"];
const ITALIC: &[&str] = &["M11 5h6M7 19h6M14 5l-4 14"];
const UNDERLINE: &[&str] = &["M7 5v6a5 5 0 0 0 10 0V5M6 20h12"];
const ALIGN_LEFT: &[&str] = &["M4 6h16M4 12h10M4 18h13"];
const ALIGN_CENTER: &[&str] = &["M4 6h16M7 12h10M5.5 18h13"];
const ALIGN_RIGHT: &[&str] = &["M4 6h16M10 12h10M7 18h13"];

fn button(
    value: &'static str,
    label: &'static str,
    paths: &'static [&'static str],
) -> ToolbarButton {
    ToolbarButton::new(value)
        .label(label)
        .icon(Glyph::Custom(paths))
}

fn toggle(
    value: &'static str,
    label: &'static str,
    paths: &'static [&'static str],
) -> ToolbarToggle {
    ToolbarToggle::new(value)
        .label(label)
        .icon(Glyph::Custom(paths))
}

fn alignment() -> ToolbarGroup {
    ToolbarGroup::new("alignment")
        .kind(ToolbarGroupType::Single)
        .default_value(["left"])
        .aria_label("Alignment")
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Toolbar::new("basic")
        .aria_label("Text formatting")
        .child(button("undo", "Undo", UNDO).shortcut("mod+z"))
        .child(button("redo", "Redo", REDO).shortcut("mod+shift+z"))
        .child(ToolbarSeparator::new())
        .child(
            toggle("bold", "Bold", BOLD)
                .shortcut("mod+b")
                .default_pressed(true),
        )
        .child(toggle("italic", "Italic", ITALIC).shortcut("mod+i"))
        .child(toggle("underline", "Underline", UNDERLINE).shortcut("mod+u"))
        .child(ToolbarSeparator::new())
        .child(
            alignment()
                .child(toggle("left", "Align left", ALIGN_LEFT))
                .child(toggle("center", "Align center", ALIGN_CENTER))
                .child(toggle("right", "Align right", ALIGN_RIGHT)),
        )
        .child(ToolbarSeparator::new())
        .child(
            button(
                "link",
                "Insert link",
                &[
                    "M10 14a4 4 0 0 0 6 .4l3-3a4 4 0 0 0-5.7-5.7l-1.5 1.5M14 10a4 4 0 0 0-6-.4l-3 3a4 4 0 0 0 5.7 5.7l1.5-1.5",
                ],
            )
            .shortcut("mod+k"),
        )
        .into_any_element()
}

pub fn text_and_menus(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let export = DropdownContent::new()
        .width(px(200.))
        .child(MenuItem::new("pdf").label("PDF document"))
        .child(MenuItem::new("markdown").label("Markdown"))
        .child(MenuItem::new("html").label("Web page"));
    // 菜单往下开,工具栏放在预览区顶部。
    div()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .child(
            Toolbar::new("text-and-menus")
                .aria_label("Document actions")
                .child(ToolbarButton::new("undo").text("Undo").shortcut("mod+z"))
                .child(ToolbarSeparator::new())
                .child(
                    ToolbarButton::new("comment")
                        .text("Comment")
                        .leading_icon(Glyph::Custom(&["M5 5h14v10H10l-5 4z"])),
                )
                .child(
                    ToolbarButton::new("export")
                        .text("Export")
                        .trailing_icon(Glyph::ChevronDown)
                        .menu(export),
                ),
        )
        .into_any_element()
}

pub fn vertical(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Toolbar::new("vertical")
        .aria_label("Drawing tools")
        .orientation(Axis::Vertical)
        .child(
            ToolbarGroup::new("tool")
                .kind(ToolbarGroupType::Single)
                .default_value(["select"])
                .aria_label("Tool")
                .child(toggle("select", "Select", &["M5 4l6 16 2.5-6.5L20 11z"]).shortcut("v"))
                .child(
                    toggle(
                        "draw",
                        "Draw",
                        &["M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3"],
                    )
                    .shortcut("p"),
                )
                .child(
                    toggle(
                        "shape",
                        "Shape",
                        &["M7 5h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z"],
                    )
                    .shortcut("r"),
                )
                .child(toggle("text", "Text", &["M5 7V5h14v2M12 5v14M9 19h6"]).shortcut("t")),
        )
        .child(ToolbarSeparator::new())
        .child(
            button(
                "color",
                "Pick color",
                &["M12.5 6.5l5 5M14.5 8.5l3-3a2.12 2.12 0 0 1 3 3l-3 3M13.5 7.5L5 16v3h3l8.5-8.5"],
            )
            .shortcut("i"),
        )
        .into_any_element()
}

pub fn ghost(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Toolbar::new("ghost")
        .aria_label("Message formatting")
        .variant(ToolbarVariant::Ghost)
        .child(toggle("bold", "Bold", BOLD).shortcut("mod+b"))
        .child(toggle("italic", "Italic", ITALIC).shortcut("mod+i"))
        .child(ToolbarSeparator::new())
        .child(button(
            "attach",
            "Attach file",
            &[
                "M19 11.5l-6.8 6.8a4.2 4.2 0 0 1-6-6L13 5.5a2.8 2.8 0 0 1 4 4l-6.8 6.8a1.4 1.4 0 0 1-2-2L14.5 8",
            ],
        ))
        .child(button(
            "emoji",
            "Add emoji",
            &["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM8.5 14a4.5 4.5 0 0 0 7 0M9 9.5h.01M15 9.5h.01"],
        ))
        .into_any_element()
}

pub fn disabled(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Toolbar::new("disabled")
        .aria_label("History")
        .child(button("undo", "Undo", UNDO).shortcut("mod+z"))
        .child(
            button("redo", "Redo", REDO)
                .shortcut("mod+shift+z")
                .disabled(true),
        )
        .child(ToolbarSeparator::new())
        .child(button(
            "history",
            "Version history",
            &["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2"],
        ))
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let orientation = if props["orientation"] == "vertical" {
        Axis::Vertical
    } else {
        Axis::Horizontal
    };
    let variant = if props["variant"] == "ghost" {
        ToolbarVariant::Ghost
    } else {
        ToolbarVariant::Outline
    };
    Toolbar::new("playground")
        .aria_label("Text formatting")
        .orientation(orientation)
        .variant(variant)
        .loop_focus(props["loop"].as_bool().unwrap_or(true))
        .child(button("undo", "Undo", UNDO).shortcut("mod+z"))
        .child(ToolbarSeparator::new())
        .child(toggle("bold", "Bold", BOLD).shortcut("mod+b"))
        .child(toggle("italic", "Italic", ITALIC).shortcut("mod+i"))
        .child(ToolbarSeparator::new())
        .child(
            alignment()
                .child(toggle("left", "Align left", ALIGN_LEFT))
                .child(toggle("right", "Align right", ALIGN_RIGHT)),
        )
        .into_any_element()
}
