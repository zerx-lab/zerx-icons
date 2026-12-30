//! Dialog:居中的模态面板,手感记录见 `components/dialog/craft.md`。
//!
//! 模态时用 `nsh-base` 的 `dialog()`(原生模态层:困住焦点、挡住页面、关闭后归还焦点、
//! `Escape` 只给最上面一层);非模态时用浮层;`contained` 时就画在父视图里。
//! 外观用本库 token,进退场用 [`presence_layers`]。

#[cfg(test)]
mod tests;

use std::cell::Cell;
use std::rc::Rc;

use nsh_base::{button as base_button, dialog as native_dialog};
use nsh_core::element::{Children, ModalAnimation, request_animation_frame};
use nsh_core::prelude::*;
use nsh_core::TransformKind;
use nsh_core::platform::InputModality;

use crate::button::{ButtonSize, ButtonSlot, ButtonVariant, Popup, button, last_pressed};
use crate::glyphs::{Glyph, glyph_with};
use crate::primitives::{Layers, Tier, presence_layers};
use crate::theme::{
    DIALOG_OFFSET, Size, box_shadows, color, current_size, is_dark, palette, radius, raise_surface,
};
use crate::tokens::FontWeight as Weight;
use crate::typography::{SANS, TextRole, typed};

/// 面板进场起点与退场终点的缩放。
const ENTER_SCALE: f32 = 0.97;
/// 面板内边距。
const PADDING: f32 = 24.0;
/// 关闭按钮到面板顶与行尾的距离。
const CLOSE_INSET: f32 = 12.0;
/// 遮罩色(RGBA),浅色与深色。
const SCRIM: (u32, u32) = (0x0000_0066, 0x0000_00CC);
/// `position="top"` 时面板顶边距窗口顶部的比例。
const TOP: f32 = 0.12;
/// 设置对话框在窗口窄于此值时收起左栏。
const NARROW: f32 = 640.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DialogSize {
    #[default]
    Sm,
    Lg,
    Xl,
}

impl DialogSize {
    fn max_width(self, size: Size) -> f32 {
        match (self, size) {
            (DialogSize::Sm, Size::Default) => 400.0,
            (DialogSize::Lg, Size::Default) => 540.0,
            (DialogSize::Xl, Size::Default) => 880.0,
            (DialogSize::Sm, Size::Compact) => 360.0,
            (DialogSize::Lg, Size::Compact) => 480.0,
            (DialogSize::Xl, Size::Compact) => 800.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DialogPosition {
    #[default]
    Center,
    Top,
}

/// `Dialog` 交给各部件的状态。
#[derive(Clone)]
struct DialogContext {
    open: Memo<bool>,
    modal: Prop<bool>,
    request: Rc<dyn Fn(bool)>,
    trigger: Signal<Option<ElementRef>>,
}

/// 命令菜单的对话框外壳:顶边固定(过滤时输入框不动)、限高、不留内边距。
/// 由 `CommandMenuDialog` 提供,只作用于紧接着的那个面板。
#[derive(Clone, Copy)]
pub(crate) struct CommandShell(pub bool);

/// 命令菜单对话框的最大高度与它占视口高度的比例。
const COMMAND_HEIGHT: f32 = 440.0;
const COMMAND_SHARE: f32 = 0.76;
/// 顶边取视口高度的 [`TOP`] 与「正中向上这么多」中靠下的一个。
const COMMAND_ABOVE: f32 = 220.0;

/// 面板交给里面部件的状态。
#[derive(Clone, Copy)]
struct PanelContext {
    /// 放了 [`DialogSettings`]:面板改为无内边距、定高。
    settings: Signal<bool>,
    description: ElementRef,
}

fn dialog_context() -> DialogContext {
    use_context::<DialogContext>().expect("Dialog 的部件要放在 <Dialog> 里")
}

/// 纯字符串子节点要包进 `text` 才显示。
fn label_child(child: nsh_core::element::Child) -> AnyElement {
    if child.__is_string() {
        text("").child(child).into_element()
    } else {
        child.into_element()
    }
}

/// The props of [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Traps focus and blocks the page while open. Read when it opens.
    #[prop(default = true)]
    pub modal: Prop<bool>,
    /// Trigger and content parts.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`Dialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// The dialog asks to open or close.
    OpenChange(bool),
}

/// Holds the open state of a dialog; draws nothing of its own.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let own = signal(props.default_open.get_untracked());
    let open = computed(move || props.open.get().unwrap_or_else(|| own.get()));
    provide_context(DialogContext {
        open,
        modal: props.modal,
        trigger: signal(None),
        request: Rc::new(move |next| {
            if open.get_untracked() == next {
                return;
            }
            if props.open.get_untracked().is_none() {
                own.set(next);
            }
            cx.emit(DialogEvent::OpenChange(next));
        }),
    });
    props.children.into_element()
}

/// The props of [`DialogTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogTriggerProps {
    /// Puts the trigger behavior on the child `Button` instead of rendering one.
    #[prop(default)]
    pub as_child: Prop<bool>,
    /// The control, or its label.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Opens the dialog.
#[component]
pub fn DialogTrigger(props: DialogTriggerProps) -> impl IntoElement {
    let dialog = dialog_context();
    let open = dialog.open;
    let request = dialog.request;
    if props.as_child.get_untracked() {
        let mut slot = ButtonSlot::inherit();
        dialog.trigger.set(Some(slot.anchor()));
        slot.on_press.push(Rc::new(move || request(true)));
        slot.expanded = Some(Rc::new(move || open.get()));
        slot.popup = Some(Popup::Dialog);
        slot.provide();
        return props.children.into_element();
    }
    let anchor = element_ref();
    dialog.trigger.set(Some(anchor));
    // 不传 `asChild`:不带外观的按钮
    base_button()
        .on_press(move || request(true))
        .has_popup(true)
        .expanded(move || Some(open.get()))
        .element_ref(&anchor)
        .cursor(Cursor::Pointer)
        .children_each(props.children, |child, _| label_child(child))
        .into_element()
}

/// The props of [`DialogContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogContentProps {
    /// Maximum width: 400, 540 or 880 (compact: 360, 480, 800).
    #[prop(default)]
    pub size: Prop<DialogSize>,
    /// Centered, or pinned 12% of the window height from the top.
    #[prop(default)]
    pub position: Prop<DialogPosition>,
    /// Shows the close button in the top corner.
    #[prop(default = true)]
    pub show_close_button: Prop<bool>,
    /// Draws the backdrop and panel inside the parent view instead of over the window.
    #[prop(default)]
    pub contained: Prop<bool>,
    /// What screen readers call the dialog, usually its title.
    pub label: Prop<Option<SharedString>>,
    /// Panel content, made on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The backdrop and the panel.
#[component]
pub fn DialogContent(props: DialogContentProps) -> impl IntoElement {
    let dialog = dialog_context();
    let nested = use_context::<PanelContext>().is_some();
    let level = raise_surface(|| DIALOG_OFFSET);
    let context = PanelContext {
        settings: signal(false),
        description: element_ref(),
    };
    provide_context(context);
    let command = use_context::<CommandShell>().is_some_and(|shell| shell.0);
    // 里面再开的对话框是普通对话框
    provide_context(CommandShell(false));
    let open = dialog.open;
    let layers = presence_layers(move || open.get(), Tier::Slow, ENTER_SCALE);
    let Layers {
        mounted,
        opacity,
        scale,
    } = layers;
    let panel = element_ref();

    // 关闭的当帧归还焦点,不等退场播完
    let trigger = dialog.trigger;
    // 没有 trigger(受控打开)时,网页版还给指针点开它的按钮;其他平台原生模态层自己归还
    let opener = stored(None::<ElementRef>);
    let target = move || {
        trigger
            .get_untracked()
            .or_else(|| opener.with(|opener| *opener))
    };
    effect(move || {
        let open = open.get();
        untracked(|| {
            if open {
                let pointer = cfg!(target_family = "wasm")
                    && input_modality() == Some(InputModality::Pointer);
                opener.replace(last_pressed().filter(|_| pointer));
            } else if mounted.get_untracked()
                && let Some(target) = target()
            {
                target.focus_back(panel);
            }
        });
    });

    let request = dialog.request;
    let modal = dialog.modal;
    // Web 版 NSH 的模态层要等退场播完移除后才解除页面的 `inert`,上面当帧的归还被浏览器忽略;
    // 移除后再还一次,焦点才回到触发器,键盘关闭时也才有焦点环
    if cfg!(target_family = "wasm") {
        let presented = Cell::new(false);
        effect(move || {
            if mounted.get() {
                presented.set(untracked(|| modal.get() && !props.contained.get()));
            } else if presented.replace(false)
                && let Some(target) = untracked(target)
            {
                target.focus_back(panel);
            }
        });
    }
    when(mounted, move || {
        let contained = props.contained.get_untracked();
        let modal = modal.get_untracked();
        let close = {
            let request = request.clone();
            move || request(false)
        };
        let passing = move |when_open: PointerEvents| {
            move || {
                if open.get() {
                    when_open
                } else {
                    PointerEvents::None
                }
            }
        };

        let backdrop = view()
            .absolute()
            .inset(px(0.0))
            .bg(move || -> AdaptiveColor {
                // 内层不再压暗一次,但仍挡住外层面板
                if nested {
                    return rgba(0x0000_0000).into();
                }
                rgba(if is_dark() { SCRIM.1 } else { SCRIM.0 }).into()
            })
            .bind_opacity(&*opacity)
            .pointer_events(passing(PointerEvents::Auto))
            // 只给指针用:不是 Tab 停靠点,读屏靠 Escape 与关闭按钮
            .focusable(false)
            .accessibility_elements_hidden(true)
            .test_id("zx-dialog-backdrop")
            .on_press(close.clone());

        let close_button = {
            let close = close.clone();
            when(
                move || props.show_close_button.get(),
                move || {
                    view()
                        .absolute()
                        .top(px(CLOSE_INSET))
                        .right(px(CLOSE_INSET))
                        .child(
                            button()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconCompact)
                                .label("Close")
                                .on_click(close.clone())
                                .child(glyph_with(Glyph::Close, Some(14.0), None)),
                        )
                },
            )
        };

        let settings = context.settings;
        // Tab 顺序里面板的起点
        let start = element_ref();
        let surface = view()
            .element_ref(&panel)
            .w_full()
            .max_w(move || -> Length {
                px(props.size.get().max_width(current_size())).into()
            })
            .rounded(radius(|r| r.container))
            .bg(move || -> AdaptiveColor { rgba(palette().surface(level.get())).into() })
            .text_color(color(|p| p.foreground))
            .font_family(SANS.family)
            .style_with(move |style| {
                if command {
                    let height = (window().height.0 * COMMAND_SHARE).min(COMMAND_HEIGHT);
                    style.flex_col().max_h(px(height)).overflow_hidden()
                } else if settings.get() {
                    let height = (window().height.0 - 64.0).min(640.0);
                    style.h(px(height)).overflow_hidden()
                } else {
                    style.p(px(PADDING))
                }
            })
            // 同 Web 版走块级布局:相邻的页头下边距与页脚上边距折叠,取大者而不是相加
            .app_class(move || (!command && !settings.get()).then(|| SharedString::from("block")))
            .bind_opacity(&*opacity)
            .bind_transform(TransformKind::Scale, &*scale)
            .child(dynamic(move || {
                view()
                    .absolute()
                    .inset(px(0.0))
                    .pointer_events(PointerEvents::None)
                    .rounded(radius(|r| r.container))
                    .shadow(box_shadows(palette().shadow(level.get())))
            }))
            .child(view().absolute().element_ref(&start))
            .child(props.children)
            // 放在末尾:打开时焦点优先落在表单字段或按钮上
            .child(close_button)
            .test_id("zx-dialog-panel");

        let holder = view()
            .absolute()
            .inset(px(0.0))
            .px(px(16.0))
            .items_center()
            .style_with(move |style| match props.position.get() {
                _ if command => {
                    let height = window().height.0;
                    let top = (height * TOP).max(height * 0.5 - COMMAND_ABOVE);
                    style.justify_start().pt(px(top.round()))
                }
                DialogPosition::Center => style.justify_center(),
                DialogPosition::Top => style
                    .justify_start()
                    .pt(px((window().height.0 * TOP).round())),
            })
            .pointer_events(passing(PointerEvents::BoxNone))
            .child(surface);

        let escape = {
            let close = close.clone();
            move || close()
        };
        if contained {
            view()
                .absolute()
                .inset(px(0.0))
                .on_key_down(move |event: &KeyEvent| {
                    let key: &str = &event.key;
                    if key == "Escape" {
                        escape();
                    }
                })
                .child(backdrop)
                .child(holder)
                .into_element()
        } else if modal {
            native_dialog()
                .optional_label(props.label)
                .accessibility_described_by(Some(context.description))
                .animation(ModalAnimation::None)
                .close_on_escape(false)
                .close_on_swipe(false)
                .closing(move || !open.get())
                .on_cancel(escape)
                .child(backdrop)
                .child(holder)
                .into_element()
        } else {
            // 浮层不自动给焦点:下一帧移到面板里第一个控件上
            request_animation_frame(move |_| start.focus_past(None, true));
            overlay()
                .inset(px(0.0))
                .role(AccessibilityRole::Dialog)
                .optional_label(props.label)
                .accessibility_described_by(Some(context.description))
                .closing(move || !open.get())
                .on_cancel(escape)
                .child(backdrop)
                .child(holder)
                .into_element()
        }
    })
}

/// The props of [`DialogHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogHeaderProps {
    /// Title and description.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Title and description, stacked.
#[component]
pub fn DialogHeader(props: DialogHeaderProps) -> impl IntoElement {
    view().gap(px(6.0)).mb(px(16.0)).child(props.children)
}

/// The props of [`DialogTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogTitleProps {
    /// The heading.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The heading that names the dialog.
#[component]
pub fn DialogTitle(props: DialogTitleProps) -> impl IntoElement {
    // 设置对话框左栏里的标题不抢导航
    let weight = if use_context::<SettingsAside>().is_some() {
        Weight::NORMAL
    } else {
        Weight::SEMIBOLD
    };
    typed(text("").child(props.children), TextRole::Title, weight)
        .role(AccessibilityRole::Header)
        .text_color(color(|p| p.foreground))
}

/// The props of [`DialogDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogDescriptionProps {
    /// The text.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Supporting text under the title.
#[component]
pub fn DialogDescription(props: DialogDescriptionProps) -> impl IntoElement {
    let mut description = typed(
        text("").child(props.children),
        TextRole::Body,
        Weight::NORMAL,
    )
    .text_color(color(|p| p.muted_foreground));
    if let Some(panel) = use_context::<PanelContext>() {
        description = description.element_ref(&panel.description);
    }
    description
}

/// The props of [`DialogFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogFooterProps {
    /// The actions.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Actions, aligned to the end of the row.
#[component]
pub fn DialogFooter(props: DialogFooterProps) -> impl IntoElement {
    view()
        .flex_row()
        .justify_end()
        .gap(px(8.0))
        .mt(px(PADDING))
        .child(props.children)
}

/// The props of [`DialogClose`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogCloseProps {
    /// Puts the close behavior on the child `Button` instead of rendering one.
    #[prop(default)]
    pub as_child: Prop<bool>,
    /// The control, or its label.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Closes the dialog.
#[component]
pub fn DialogClose(props: DialogCloseProps) -> impl IntoElement {
    let dialog = dialog_context();
    let request = dialog.request;
    if props.as_child.get_untracked() {
        let mut slot = ButtonSlot::inherit();
        slot.on_press.push(Rc::new(move || request(false)));
        slot.provide();
        return props.children.into_element();
    }
    base_button()
        .on_press(move || request(false))
        .cursor(Cursor::Pointer)
        .children_each(props.children, |child, _| label_child(child))
        .into_element()
}

// 设置对话框的版式,对应 Web 版 `dialogSettingsAttrs`。侧栏等 `Sidebar` 组件到位后换掉。

#[derive(Clone, Copy)]
struct SettingsAside;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DialogSettingsName {
    /// 左栏,窄屏隐藏。
    #[default]
    Aside,
    #[prop(rename = "aside-header")]
    AsideHeader,
    Main,
    Header,
    /// 只在窄屏显示,代替左栏。
    Narrow,
    Heading,
    Subheading,
    /// 滚动区里的分组。
    Body,
    Row,
    #[prop(rename = "row-text")]
    RowText,
    Label,
    Description,
}

/// The props of [`DialogSettings`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogSettingsProps {
    /// The sidebar and the main column.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Turns the dialog into a settings layout: no padding, a fixed height and two columns.
#[component]
pub fn DialogSettings(props: DialogSettingsProps) -> impl IntoElement {
    if let Some(panel) = use_context::<PanelContext>() {
        panel.settings.set(true);
        cleanup(move || panel.settings.set(false));
    }
    view().flex_row().flex_1().min_h(px(0.0)).child(props.children)
}

/// The props of [`DialogSettingsPart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogSettingsPartProps {
    /// Which part of the layout. Read once.
    #[prop(default)]
    pub name: Prop<DialogSettingsName>,
    /// The last row has no divider.
    #[prop(default)]
    pub last: Prop<bool>,
    /// The content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// One part of the settings layout.
#[component]
pub fn DialogSettingsPart(props: DialogSettingsPartProps) -> impl IntoElement {
    use DialogSettingsName as Name;
    let name = props.name.get_untracked();
    if name == Name::Aside {
        provide_context(SettingsAside);
    }
    let narrow = || window().width.0 < NARROW;
    let part = view();
    let part = match name {
        Name::Aside => part
            .w(px(208.0))
            .flex_shrink_0()
            .min_h(px(0.0))
            .style_with(move |s| if narrow() { s.hidden() } else { s })
            .bg(move || -> AdaptiveColor {
                // `overlay` 3%
                rgba((palette().overlay & 0xFFFF_FF00) | 0x08).into()
            }),
        Name::AsideHeader => part.px(px(16.0)).pt(px(20.0)).pb(px(8.0)),
        Name::Main => part.flex_1().min_w(px(0.0)).min_h(px(0.0)),
        Name::Header => part
            .flex_shrink_0()
            .gap(px(4.0))
            .pt(px(20.0))
            .pb(px(16.0))
            .pl(px(24.0))
            // 行尾多让出一截给关闭按钮
            .pr(px(48.0)),
        Name::Narrow => typed(part, TextRole::Title, Weight::NORMAL)
            .gap(px(12.0))
            .style_with(move |s| if narrow() { s } else { s.hidden() }),
        Name::Heading => typed(part, TextRole::Title, Weight::NORMAL)
            .style_with(move |s| if narrow() { s.hidden() } else { s }),
        Name::Subheading => typed(part, TextRole::Body, Weight::NORMAL)
            .text_color(color(|p| p.muted_foreground))
            .style_with(move |s| if narrow() { s.hidden() } else { s }),
        Name::Body => part.px(px(24.0)).pb(px(24.0)),
        Name::Row => part
            .flex_row()
            .justify_between()
            .items_center()
            .gap(px(24.0))
            .py(px(16.0))
            .style_with(move |s| {
                if props.last.get() {
                    s
                } else {
                    s.border_b_1()
                }
            })
            .border_color(color(|p| p.border)),
        Name::RowText => part.gap(px(2.0)).min_w(px(0.0)).flex_shrink(1.0),
        Name::Label => typed(part, TextRole::Body, Weight::NORMAL),
        Name::Description => typed(part, TextRole::Caption, Weight::NORMAL)
            .text_color(color(|p| p.muted_foreground)),
    };
    part.children_each(props.children, |child, _| label_child(child))
}
