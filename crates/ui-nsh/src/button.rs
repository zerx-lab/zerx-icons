//! 按钮。语义、焦点和键盘来自 `nsh_base::button` / `link`;手感记录见 `components/button/craft.md`。
//!
//! 结构:根(定尺寸与命中区域)里铺一层底面(底色、`tertiary` 的环),内容盖在上面。
//! 按下时底面四边各内缩 1px([`press`]),内容不动。
//!
//! 外层触发器(对话框、下拉菜单、提示)用 [`ButtonSlot`] 把行为交给里面的按钮:按下事件
//! 只派发给最内层可按的元素,包一层 `view().on_press` 是收不到的。

use std::cell::Cell;
use std::rc::Rc;

use nsh_base::{button as base_button, link as base_link};
use nsh_core::{AccessibilityState, Checked, LineHeight};
use nsh_core::element::StyleRefinement;
use nsh_core::prelude::*;

use crate::glyphs::{STROKE_WIDTH, stroke_scope};
use crate::kbd::{KbdTone, Keys, keycaps, split_keys};
use crate::primitives::{Press, Tier, color_transition, fade, press, spinner};
use crate::theme::{Size, color, palette, radii, scope_size, sizes};
use crate::tokens::{FontWeight as Weight, Palette};
use crate::typography::{TextRole, type_role, typed};

#[cfg(test)]
mod tests;

/// 悬停时图标的线宽。
const HOVER_STROKE: f32 = 2.0;
/// 禁用时的不透明度。
const DIMMED: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Ghost,
    Destructive,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum ButtonSize {
    #[default]
    Default,
    Compact,
    Icon,
    #[prop(rename = "icon-compact")]
    IconCompact,
}

impl ButtonSize {
    fn theme_size(self) -> Size {
        match self {
            ButtonSize::Default | ButtonSize::Icon => Size::Default,
            ButtonSize::Compact | ButtonSize::IconCompact => Size::Compact,
        }
    }

    fn icon_only(self) -> bool {
        matches!(self, ButtonSize::Icon | ButtonSize::IconCompact)
    }
}

/// 左右内边距、有图标那一侧的内边距、间距。
fn spacing(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Default => (16.0, 12.0, 6.0),
        Size::Compact => (12.0, 8.0, 4.0),
    }
}

/// 里面的按钮要带上的弹层种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Popup {
    /// 菜单、列表:打开时按钮保持按下色。
    Menu,
    /// 对话框盖住触发按钮,不保持按下色。
    Dialog,
}

/// 外层触发器交给子树里第一个 [`Button`] 的行为。触发器在自己的组件体里
/// `let mut slot = ButtonSlot::inherit();`,加上回调后 `slot.provide();`,再放置子节点。
/// 禁用与 loading 的按钮不触发任何回调。
#[derive(Clone, Default)]
pub struct ButtonSlot {
    /// 挂到按钮根元素上的引用,见 [`Self::anchor`]。
    pub anchor: Option<ElementRef>,
    pub on_press: Vec<Rc<dyn Fn()>>,
    pub on_press_down: Vec<Rc<dyn Fn()>>,
    /// 指针移入(`true`)和移出;触摸没有。
    pub on_hover: Vec<Rc<dyn Fn(bool)>>,
    /// 得到(`true`)和失去焦点。
    pub on_focus: Vec<Rc<dyn Fn(bool)>>,
    pub on_key_down: Vec<Rc<dyn Fn(&KeyEvent)>>,
    /// 弹层是否开着(`aria-expanded`)。
    pub expanded: Option<Rc<dyn Fn() -> bool>>,
    /// `aria-haspopup`。
    pub popup: Option<Popup>,
    /// 读屏在按钮名之后念的补充说明,如提示的内容。
    pub description: Option<Rc<dyn Fn() -> SharedString>>,
    /// 在整组共用高亮的容器里:按钮不画自己的悬停底,文字按这里给的状态变亮。
    pub lit: Option<Rc<dyn Fn() -> bool>>,
    /// 这一刻能否用 Tab 停在按钮上;`None` 总能。要配合 `anchor` 或焦点、按键回调。
    pub tab_stop: Option<Rc<dyn Fn() -> bool>>,
    /// 这是个开关:`radio` 是单选组里的一项。要配合 `anchor` 或焦点、按键回调。
    pub toggle: Option<ToggleSlot>,
}

/// 见 [`ButtonSlot::toggle`]。
#[derive(Clone)]
pub struct ToggleSlot {
    pub radio: bool,
    pub on: Rc<dyn Fn() -> bool>,
}

impl ButtonSlot {
    /// 外层触发器已经给的行为,没有则为空。在它上面继续加,嵌套的触发器都生效。
    pub fn inherit() -> Self {
        use_context::<ButtonSlot>().unwrap_or_default()
    }

    /// 按钮根元素的引用,用来定位弹层或交还焦点。
    pub fn anchor(&mut self) -> ElementRef {
        *self.anchor.get_or_insert_with(element_ref)
    }

    /// 交给之后放置的子节点。
    pub fn provide(self) {
        provide_context(self);
    }
}

/// 容器把里面的按钮压到固定高度(ChatMessage 的操作、紧凑 InputMessage 的操作行)。
/// `height` 为 `None` 时按钮照常按尺寸档取高;`caption` 时文字同时换成 caption。
#[derive(Clone, Copy)]
pub(crate) struct ButtonBox {
    pub height: Prop<Option<f32>>,
    pub caption: bool,
}

/// The props of [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// Visual style.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// 36px or 28px tall; the icon sizes are square. Omitted, follows the surrounding size setting.
    #[prop(default)]
    pub size: Prop<Option<ButtonSize>>,
    /// Shows a spinner over the content and blocks clicks. The width does not change.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Holds the pressed colors, for a button that has something open.
    #[prop(default)]
    pub active: Prop<bool>,
    /// Dims the button and blocks interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Icon before the label. Ignored by icon sizes.
    pub leading_icon: Prop<Option<Slot>>,
    /// Icon after the label. Ignored by icon sizes.
    pub trailing_icon: Prop<Option<Slot>>,
    /// Key caps after the label, shown as written. Display only; bind the keys yourself. Ignored by icon sizes.
    #[prop(default)]
    pub shortcut: Prop<Keys>,
    /// Renders a link that looks like the button. Whether it is a link is read once.
    pub href: Prop<Option<SharedString>>,
    /// Accessible name. Required for icon-only buttons.
    pub label: Prop<Option<SharedString>>,
    /// The label, or the icon for icon sizes.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`Button`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// Click, Enter or Space.
    Click,
}

/// 按钮要跟随的状态,都是可复制的句柄。
#[derive(Clone, Copy)]
struct State {
    inert: Memo<bool>,
    held: Memo<bool>,
    icon_only: Memo<bool>,
    hovered: Signal<bool>,
    pressing: Press,
    /// 外层容器给的亮起状态,见 [`ButtonSlot::lit`]。
    lit: Memo<Option<bool>>,
}

thread_local! {
    static PRESSED: Cell<Option<ElementRef>> = const { Cell::new(None) };
}

/// 指针或按键最近按下的按钮。网页版按下不移焦点(同 macOS),浏览器里点按钮会聚焦它:
/// 没有 trigger 的对话框靠它把焦点还给打开它的按钮。
pub(crate) fn last_pressed() -> Option<ElementRef> {
    PRESSED.get()
}

/// Button with five variants, two sizes, a loading state, icons and shortcut caps.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let slot = use_context::<ButtonSlot>();
    if slot.is_some() {
        // 只给第一个按钮,里面嵌的按钮不要
        provide_context(ButtonSlot::default());
    }
    let slot = slot.unwrap_or_default();

    let size = scope_size(move || props.size.get().map(ButtonSize::theme_size));
    let menu = slot.popup == Some(Popup::Menu);
    let expanded = slot.expanded;
    let state = State {
        inert: computed(move || props.disabled.get() || props.loading.get()),
        held: computed({
            let expanded = expanded.clone();
            move || props.active.get() || (menu && expanded.as_ref().is_some_and(|open| open()))
        }),
        icon_only: computed(move || props.size.get().is_some_and(ButtonSize::icon_only)),
        hovered: signal(false),
        pressing: press(),
        lit: {
            let lit = slot.lit;
            computed(move || lit.as_ref().map(|lit| lit()))
        },
    };
    let State {
        inert,
        hovered,
        pressing,
        ..
    } = state;

    // 按住期间被禁用(点击后进入 loading)收不到抬起事件
    effect(move || {
        if inert.get() {
            untracked(|| pressing.release());
        }
    });
    let stroke = stroke_scope();
    effect(move || {
        let width = if hovered.get() && !inert.get() {
            HOVER_STROKE
        } else {
            STROKE_WIDTH
        };
        fade(&stroke, width, Tier::Fast);
    });

    let click = move || cx.emit(ButtonEvent::Click);
    let on_hover = slot.on_hover;
    let hover: Rc<dyn Fn(bool)> = Rc::new(move |over| {
        hovered.set(over);
        on_hover.iter().for_each(|handler| handler(over));
    });
    let (enter, leave) = (hover.clone(), hover);

    if props.href.get_untracked().is_some() {
        // 链接组件不给按下事件,按下态用样式(见 `dress`)
        let mut root = base_link()
            .href(move || props.href.get())
            .disabled(move || inert.get())
            .accessibility_label(props.label)
            .on_press(click)
            .on_mouse_enter(move |_: &MouseEvent| enter(true))
            .on_mouse_leave(move |_: &MouseEvent| leave(false))
            .focus_visible(ring);
        for handler in slot.on_press {
            root = root.on_press(move || handler());
        }
        if let Some(description) = slot.description {
            root = root.accessibility_description(move || description());
        }
        return dress(root.group(), &props, state, size, true).into_element();
    }

    // 定位弹层、交还焦点和听按键要挂在视图上,内建组件的元素挂不了,这时用语义相同的视图
    if slot.anchor.is_none() && slot.on_key_down.is_empty() && slot.on_focus.is_empty() {
        let node = element_ref();
        let mut root = base_button()
            .element_ref(&node)
            .on_press_down(move || PRESSED.set(Some(node)))
            .disabled(move || inert.get())
            .busy(move || props.loading.get())
            .expanded(move || expanded.as_ref().map(|open| open()))
            .has_popup(slot.popup.is_some())
            .accessibility_label(props.label)
            .on_press(click)
            .on_press_down(move || pressing.down())
            .on_press_up(move || pressing.release())
            .on_mouse_enter(move |_: &MouseEvent| enter(true))
            .on_mouse_leave(move |_: &MouseEvent| leave(false))
            .focus_visible(ring);
        for handler in slot.on_press {
            root = root.on_press(move || handler());
        }
        for handler in slot.on_press_down {
            root = root.on_press_down(move || handler());
        }
        if let Some(description) = slot.description {
            root = root.accessibility_description(move || description());
        }
        return dress(root, &props, state, size, false).into_element();
    }

    let has_popup = slot.popup.is_some();
    let toggle = slot.toggle;
    let radio = toggle.as_ref().is_some_and(|toggle| toggle.radio);
    let mut root = view()
        .role(if radio {
            AccessibilityRole::Radio
        } else {
            AccessibilityRole::Button
        })
        .disabled(move || inert.get())
        .accessibility_state(move || AccessibilityState {
            busy: props.loading.get(),
            expanded: expanded.as_ref().map(|open| open()),
            has_popup,
            checked: toggle.as_ref().map(|toggle| {
                if (toggle.on)() {
                    Checked::True
                } else {
                    Checked::False
                }
            }),
            ..AccessibilityState::default()
        })
        .on_press(move |_: &PressEvent| click())
        .on_mouse_enter(move |_: &MouseEvent| enter(true))
        .on_mouse_leave(move |_: &MouseEvent| leave(false))
        .focus_visible(ring)
        .optional_label(props.label);
    let node = slot.anchor.unwrap_or_else(element_ref);
    root = root
        .element_ref(&node)
        .on_press_down(move |_: &PressEvent| PRESSED.set(Some(node)));
    if let Some(description) = slot.description {
        root = root.accessibility_description(move || description());
    }
    for handler in slot.on_press {
        root = root.on_press(move |_: &PressEvent| handler());
    }
    for handler in slot.on_press_down {
        root = root.on_press_down(move |_: &PressEvent| handler());
    }
    for handler in slot.on_key_down {
        root = root.on_key_down(move |event: &KeyEvent| handler(event));
    }
    if let Some(stop) = slot.tab_stop {
        root = root.focusable(move || stop() && !inert.get());
    }
    if !slot.on_focus.is_empty() {
        let focus: Rc<[_]> = slot.on_focus.into();
        let blur = focus.clone();
        root = root
            .on_focus(move |_: &()| focus.iter().for_each(|handler| handler(true)))
            .on_blur(move |_: &()| blur.iter().for_each(|handler| handler(false)));
    }
    dress(pressing.attach(root), &props, state, size, false).into_element()
}

/// 键盘焦点环,贴着按钮外沿。
pub(crate) fn ring(style: StyleRefinement) -> StyleRefinement {
    style
        .outline(px(1.0))
        .outline_color(color(|p| p.focus_ring))
        .outline_offset(px(0.0))
}

/// 给根元素套上样式和内容,三种根元素共用。`pressed_by_style` 时按下态由分组样式给出。
fn dress<V: Styled + ParentElement>(
    root: V,
    props: &ButtonProps,
    state: State,
    size: impl Fn() -> Size + Copy + 'static,
    pressed_by_style: bool,
) -> V {
    let State {
        inert,
        held,
        icon_only,
        hovered,
        pressing,
        lit,
    } = state;
    let variant = props.variant;
    let (leading_icon, trailing_icon, shortcut) =
        (props.leading_icon, props.trailing_icon, props.shortcut);
    let (loading, disabled, children) = (props.loading, props.disabled, props.children);
    let hot = move || lit.get().unwrap_or_else(|| hovered.get() && !inert.get());
    // 整组共用高亮时悬停底由它画
    let washed = move || lit.get().is_none() && hovered.get() && !inert.get();
    let background = move |pressed: bool, hovered: bool| -> AdaptiveColor {
        rgba(fill(
            variant.get(),
            &palette(),
            pressed,
            hovered,
            held.get(),
        ))
        .into()
    };
    let caps = computed(move || {
        if icon_only.get() {
            Vec::new()
        } else {
            split_keys(&shortcut.get())
        }
    });
    // 一侧是图标(或键帽)时那一侧的内边距少 4px
    let padding = move |leading: bool| -> Length {
        let (pad, pad_icon, _) = spacing(size());
        let adorned = if leading {
            leading_icon.get().is_some()
        } else {
            trailing_icon.get().is_some() || !caps.with(Vec::is_empty)
        };
        px(if icon_only.get() {
            0.0
        } else if adorned {
            pad_icon
        } else {
            pad
        })
        .into()
    };
    let boxed = use_context::<ButtonBox>();
    let fixed = move || boxed.and_then(|boxed| boxed.height.get());
    let control = move || fixed().unwrap_or_else(|| sizes(Some(size())).control);
    let captioned = move || boxed.is_some_and(|boxed| boxed.caption) && fixed().is_some();

    let mut surface = color_transition(pressing.surface())
        .rounded(move || -> Length {
            // 静止时底面铺满根,外沿圆角比控件圆角大 1;按下内缩后回到控件圆角
            px(radii().control + if pressing.pressed() { 0.0 } else { 1.0 }).into()
        })
        .bg(move || background(pressing.pressed(), washed()))
        .border_1()
        .border_color(move || -> AdaptiveColor {
            rgba(match variant.get() {
                ButtonVariant::Tertiary => palette().border,
                _ => 0,
            })
            .into()
        });
    if pressed_by_style {
        surface = surface.group_active(move |style| {
            style
                .inset(px(1.0))
                .rounded(move || -> Length { px(radii().control).into() })
                .bg(move || background(true, false))
        });
    }

    let label = view()
        .flex_row()
        .items_center()
        .children_each(children, |child, _| {
            if child.__is_string() {
                text("").whitespace_nowrap().child(child).into_element()
            } else {
                child.into_element()
            }
        });
    let icon_slot = move |icon: Prop<Option<Slot>>| {
        icon.place(move |place| {
            place
                .flex_shrink_0()
                .style_when(move || icon_only.get(), |style| style.hidden())
        })
    };
    let row = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(move || -> Length { px(spacing(size()).2).into() })
        .opacity(move || if loading.get() { 0.0_f32 } else { 1.0 })
        .child(icon_slot(leading_icon))
        .child(label)
        .child(icon_slot(trailing_icon))
        .child(when(
            move || !caps.with(Vec::is_empty),
            move || {
                // 只是提示,读屏只念按钮名
                view()
                    .accessibility_elements_hidden(true)
                    .child(keycaps(
                        move || caps.get(),
                        move || match variant.get() {
                            ButtonVariant::Primary => KbdTone::Inverted,
                            _ => KbdTone::Default,
                        },
                    ))
            },
        ));
    let content = view()
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .child(row)
        .child(when(
            move || loading.get(),
            move || {
                view()
                    .absolute()
                    .inset(px(0.0))
                    .items_center()
                    .justify_center()
                    .child(spinner(move || sizes(Some(size())).icon))
            },
        ));

    color_transition(typed(root, TextRole::Body, Weight::NORMAL))
        .text_size(move || -> Length { px(type_role(role(captioned())).size).into() })
        .line_height(move || -> LineHeight { px(type_role(role(captioned())).line_height).into() })
        .flex_row()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .h(move || -> Length { px(control()).into() })
        .min_w(move || -> Length { px(if icon_only.get() { control() } else { 0.0 }).into() })
        .ps(move || padding(true))
        .pe(move || padding(false))
        .rounded(move || -> Length { px(radii().control + 1.0).into() })
        .text_color(move || -> AdaptiveColor { rgba(ink(variant.get(), &palette(), hot())).into() })
        .opacity(move || {
            if disabled.get() && !loading.get() {
                DIMMED
            } else {
                1.0
            }
        })
        .style_when(move || !inert.get(), |style| style.cursor(Cursor::Pointer))
        .child(surface)
        .child(content)
}

fn role(captioned: bool) -> TextRole {
    if captioned {
        TextRole::Caption
    } else {
        TextRole::Body
    }
}

/// 底色。保持按下高于按下,按下高于悬停。
fn fill(
    variant: ButtonVariant,
    p: &Palette,
    pressed: bool,
    hovered: bool,
    held: bool,
) -> u32 {
    let (rest, hover, down, hold) = match variant {
        ButtonVariant::Primary => (
            p.foreground,
            p.primary_hover,
            p.primary_active,
            p.primary_active,
        ),
        ButtonVariant::Secondary => (p.tint, p.tint_hover, p.tint, p.tint),
        ButtonVariant::Tertiary | ButtonVariant::Ghost => (0, p.hover, p.active, p.active),
        ButtonVariant::Destructive => (
            p.destructive_tint,
            p.destructive_tint_hover,
            p.destructive_tint,
            p.destructive_tint_hover,
        ),
    };
    if held {
        hold
    } else if pressed {
        down
    } else if hovered {
        hover
    } else {
        rest
    }
}

/// 文字与图标颜色。
fn ink(variant: ButtonVariant, p: &Palette, hovered: bool) -> u32 {
    match variant {
        ButtonVariant::Primary => p.background,
        ButtonVariant::Secondary | ButtonVariant::Tertiary => p.foreground,
        ButtonVariant::Ghost if hovered => p.foreground,
        ButtonVariant::Ghost => p.muted_foreground,
        ButtonVariant::Destructive => p.destructive_tint_foreground,
    }
}
