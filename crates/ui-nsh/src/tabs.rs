//! 标签页。手感记录见 `components/tabs/craft.md`。
//!
//! 手动激活:方向键只移焦点,按下才选中。`nsh_base::tabs` 移焦点时就选中,也不报告焦点,
//! 所以 tab 是自己的视图(`role="tab"`)。

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use nsh_core::element::{Owner, layout_rtl};
use nsh_core::prelude::*;
use nsh_core::{FadingEdge, RevealOptions, ScrollAlignment, ScrollbarSetting};

use crate::checkbox_group::weighted_label_max;
use crate::field::faded;
use crate::glyphs::{STROKE_WIDTH, stroke_scope};
use crate::primitives::{
    Group, Highlight, IndicatorShape, Roving, Tier, color_transition, fade, group, highlight,
    indicator, roving,
};
use crate::theme::{
    Size, color, current_size, palette, radius, reduced_motion, scope_size, sizes,
};

#[cfg(test)]
mod tests;

/// tab 之间的缝。
const GAP: f32 = 2.0;
/// 给外扩 2px 的焦点环留的地方,不被滚动裁掉。
pub(crate) const BLEED: f32 = 4.0;
/// 还有内容可滚的一侧渐隐的长度。
const FADE: f32 = 32.0;
/// 悬停药丸相对选中药丸的不透明度。
const HOVER_SHARE: f32 = 0.4;
/// 悬停与选中时图标的线宽。
const LIT_STROKE: f32 = 2.0;

#[derive(Clone)]
struct TabsContext {
    selected: Memo<SharedString>,
    pick: Rc<dyn Fn(SharedString)>,
    /// 没给初值时用第一个 tab。
    first: Signal<SharedString>,
    active_label: Prop<bool>,
    /// value → 标签文字,面板用它做名称。
    labels: Signal<HashMap<SharedString, SharedString>>,
}

#[derive(Clone)]
struct ListContext {
    items: Group,
    highlight: Highlight,
    roving: Roving,
    values: Stored<BTreeMap<usize, Prop<SharedString>>>,
    /// tab 增减时变化;`values` 不是响应式的,读它的计算要订阅这个。
    revision: Signal<usize>,
    /// 方向键停着的 tab。不是停靠点的视图聚焦不了,聚焦前先让它成为停靠点。
    cursor: Signal<Option<usize>>,
}

/// The props of [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// Controlled value. Pair it with onValueChange.
    pub value: Prop<Option<SharedString>>,
    /// Initial value when uncontrolled; unset is the first tab.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Tabs with an icon show their label only while selected.
    #[prop(default)]
    pub active_label: Prop<bool>,
    /// Size of every tab. Without it, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
    /// TabsList and TabsPanel.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`Tabs`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsEvent {
    /// Another tab was chosen.
    #[args(value)]
    ValueChange(SharedString),
}

/// Holds the selected tab; draws nothing of its own.
#[component]
pub fn Tabs(props: TabsProps, cx: Scope<TabsEvent>) -> impl IntoElement {
    let _ = scope_size(move || props.size.get());
    let own = signal(props.default_value.get_untracked());
    let first = signal(SharedString::default());
    let selected = computed(move || {
        props.value.get().unwrap_or_else(|| {
            let own = own.get();
            if own.is_empty() { first.get() } else { own }
        })
    });
    let pick = move |value: SharedString| {
        if selected.get_untracked() == value {
            return;
        }
        if props.value.get_untracked().is_none() {
            own.set(value.clone());
        }
        cx.emit(TabsEvent::ValueChange(value));
    };
    provide_context(TabsContext {
        selected,
        pick: Rc::new(pick),
        first,
        active_label: props.active_label,
        labels: signal(HashMap::new()),
    });
    props.children.into_element()
}

/// The props of [`TabsList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsListProps {
    /// Accessible name of the tab list.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// TabsItem buttons.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The row of tabs, with a gliding pill under the selected one.
#[component]
pub fn TabsList(props: TabsListProps) -> impl IntoElement {
    let tabs = use_context::<TabsContext>().expect("TabsList 要放在 Tabs 里");
    let items = group();
    let hover = highlight(items.clone()).no_crossing();
    let roving = roving(items.clone());
    roving.light(hover.clone());
    let values = stored(BTreeMap::<usize, Prop<SharedString>>::new());
    let selected = tabs.selected;
    let revision = signal(0_usize);
    let pill = indicator(
        items.clone(),
        move || {
            let value = selected.get();
            // `values` 不是响应式的;tab 在指示器之后才登记,靠 revision 重新找一遍
            revision.get();
            values.with(|all| {
                all.iter()
                    .find(|(_, other)| other.get() == value)
                    .map(|(&index, _)| index)
            })
        },
        IndicatorShape::Fill,
    );
    {
        let pill = pill.clone();
        let active_label = tabs.active_label;
        effect(move || pill.follow_resizes(active_label.get()));
    }
    provide_context(ListContext {
        items,
        highlight: hover.clone(),
        roving: roving.clone(),
        values,
        revision,
        cursor: signal(None),
    });

    let row = view()
        .flex_row()
        .items_center()
        .gap(px(GAP))
        .p(px(BLEED))
        .role(AccessibilityRole::Tablist)
        .optional_label(move || Some(props.aria_label.get()).filter(|label| !label.is_empty()));
    let pick = tabs.pick.clone();
    let row = hover
        // 点在缝里等于点亮着的 tab
        .attach(row, move |index| {
            if let Some(value) = values.with(|all| all.get(&index).copied()) {
                pick(value.get_untracked());
            }
        })
        .focusable(false)
        .child(
            pill.follower_view()
                .bg(color(|p| p.active))
                .rounded(radius(|r| r.item))
                .test_id("zx-tabs-pill"),
        )
        .child(
            hover
                .follower_view()
                .bg(move || -> AdaptiveColor { rgba(faded(palette().active, HOVER_SHARE)).into() })
                .rounded(radius(|r| r.item)),
        )
        .child(props.children)
        .child(roving.ring_view());
    scroll()
        .horizontal()
        .scrollbar(ScrollbarSetting::Hidden)
        .fading_edge_length(|| FadingEdge::both(px(FADE)))
        .m(px(-BLEED))
        .flex_shrink_0()
        .child(row.self_start())
}

/// The props of [`TabsItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsItemProps {
    /// Value the tabs take when this one is chosen.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Tab text and accessible name.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Icon before the label.
    pub icon: Prop<Option<Slot>>,
}

/// 文字的收展:量出的宽度与 0 之间过渡,收起时读屏读不到。
fn reveal_label(
    open: Memo<bool>,
    inset: impl Fn() -> f32 + 'static,
    label: Prop<SharedString>,
    selected: Memo<bool>,
    max: Option<f32>,
) -> View {
    let outer = element_ref();
    let width = signal(None::<f32>);
    let opacity = animated_value(if open.get_untracked() { 1.0 } else { 0.0 });
    effect(move || {
        let open = open.get();
        untracked(|| {
            fade(&opacity, if open { 1.0 } else { 0.0 }, Tier::Fast);
        });
    });
    view()
        .element_ref(&outer)
        .flex_row()
        .overflow_hidden()
        .accessibility_elements_hidden(true)
        .w(move || -> Length {
            if !open.get() {
                px(0.0).into()
            } else {
                match width.get() {
                    Some(width) => px(width).into(),
                    None => auto().into(),
                }
            }
        })
        .bind_opacity(&opacity)
        .child(
            view()
                .flex_shrink_0()
                .pl(move || -> Length { px(inset()).into() })
                .on_layout(move |bounds: &Bounds<Points>| width.set(Some(bounds.size.width.0)))
                .child(weighted_label_max(label, move || selected.get(), max)),
        )
}

/// 套在某个 `TabsItem` 外的组件(DataTable 保存的视图)经它给标签加东西。
#[derive(Clone)]
pub(crate) struct TabDecor {
    /// 标签文字不画(另有输入框叠在上面)。
    pub ghost: Memo<bool>,
    /// 标签文字最宽,超出省略。
    pub label_max: f32,
    /// 给标签节点加监听;第二个参数是它的节点,可以拿来聚焦。
    pub decorate: Rc<dyn Fn(View, ElementRef) -> View>,
}

/// One tab of a [`TabsList`].
#[component]
pub fn TabsItem(props: TabsItemProps) -> impl IntoElement {
    let decor = use_context::<TabDecor>();
    let ghost = decor.as_ref().map(|decor| decor.ghost);
    let label_max = decor.as_ref().map(|decor| decor.label_max);
    let tabs = use_context::<TabsContext>().expect("TabsItem 要放在 Tabs 里");
    let ListContext {
        items,
        highlight,
        roving,
        values,
        revision,
        cursor,
    } = use_context::<ListContext>().expect("TabsItem 要放在 TabsList 里");
    let TabsContext {
        selected: current,
        pick,
        first,
        active_label,
        labels,
    } = tabs;
    let index = roving.claim();
    let selected = computed(move || current.get() == props.value.get());
    values.with(|all| all.insert(index, props.value));
    revision.update(|n| *n += 1);
    cleanup(move || {
        values.try_with(|all| all.remove(&index));
        if revision.try_get().is_some() {
            revision.update(|n| *n += 1);
        }
    });
    if index == 0 {
        effect(move || first.set(props.value.get()));
    }
    effect(move || {
        let (value, label) = (props.value.get(), props.label.get());
        untracked(|| {
            labels.update(|all| {
                all.insert(value, label);
            });
        });
    });

    let item = items.item(index, || false, move || selected.get());
    let node = item.node();
    roving.register(index, node);
    let lit = computed(move || highlight.active() == Some(index));
    let bright = computed(move || selected.get() || lit.get());

    let stroke = stroke_scope();
    effect(move || {
        let width = if bright.get() { LIT_STROKE } else { STROKE_WIDTH };
        fade(&stroke, width, Tier::Fast);
    });
    let has_icon = computed(move || props.icon.get().is_some());
    let folding = computed(move || active_label.get() && has_icon.get());
    let open = computed(move || !folding.get() || selected.get());
    // 收展时整排 tab 一起滑到新位置,不只是变宽的那个
    effect(move || {
        let _ = current.get();
        untracked(|| {
            if active_label.get() && !reduced_motion() {
                node.animate_layout(Tier::Fast.layout());
            }
        });
    });
    // 一个 Tab 停靠点:方向键停着的;否则选中的,没有匹配时是第一个
    let tab_stop = computed(move || {
        if let Some(cursor) = cursor.get() {
            return cursor == index;
        }
        let value = current.get();
        revision.get();
        selected.get()
            || values.with(|all| {
                all.keys().next() == Some(&index)
                    && !all.values().any(|other| other.get() == value)
            })
    });

    let activate = move || pick(props.value.get_untracked());
    let (keys, focusing, blurring) = (roving.clone(), roving.clone(), roving);
    let owner = Owner::current();
    let tab = color_transition(view())
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap(move || -> Length {
            px(if folding.get() {
                0.0
            } else {
                sizes(None).gap
            })
            .into()
        })
        .h(move || -> Length { px(sizes(None).control).into() })
        .px(move || -> Length { px(sizes(None).pad_control).into() })
        .rounded(radius(|r| r.item))
        .cursor_pointer()
        .role(AccessibilityRole::Tab)
        .label(props.label)
        .accessibility_state(move || AccessibilityState {
            selected: selected.get(),
            ..AccessibilityState::default()
        })
        .focusable(move || tab_stop.get())
        .text_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if ghost.is_some_and(|ghost| ghost.get()) {
                0
            } else if bright.get() {
                palette.foreground
            } else {
                palette.muted_foreground
            })
            .into()
        })
        .on_press(move |_: &PressEvent| activate())
        .on_press_down(move |_: &PressEvent| node.focus())
        .on_focus(move |_: &()| {
            focusing.has_focus(index);
            node.reveal(RevealOptions::default().vertical(ScrollAlignment::Nearest));
        })
        .on_blur(move |_: &()| {
            if cursor.get_untracked() == Some(index) {
                cursor.set(None);
            }
            blurring.lost_focus(index, &owner);
        })
        .on_key_down(move |event: &KeyEvent| {
            // 带修饰键的方向键留给使用方(保存视图用 Alt 移动标签)
            if event.modifiers.alt || event.modifiers.cmd || event.modifiers.ctrl {
                return;
            }
            let (back, forward) = if layout_rtl() {
                ("ArrowRight", "ArrowLeft")
            } else {
                ("ArrowLeft", "ArrowRight")
            };
            let target = match &*event.key {
                key if key == forward => keys.neighbor(index, 1),
                key if key == back => keys.neighbor(index, -1),
                "Home" => keys.first(),
                "End" => keys.last(),
                _ => None,
            };
            if let Some(target) = target {
                cursor.set(Some(target));
                keys.focus(target);
            }
        })
        .child(props.icon.place(|place| place.flex_shrink_0().accessibility_elements_hidden(true)))
        .child(reveal_label(
            open,
            move || match (folding.get(), current_size()) {
                (false, _) => 0.0,
                (true, Size::Default) => 8.0,
                (true, Size::Compact) => 6.0,
            },
            props.label,
            selected,
            label_max,
        ));
    let tab = match decor {
        Some(decor) => (decor.decorate)(tab, node),
        None => tab,
    };
    item.attach(tab)
}

/// The props of [`TabsPanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsPanelProps {
    /// Shown while the tabs have this value.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The panel's content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The content of one tab, mounted only while selected.
#[component]
pub fn TabsPanel(props: TabsPanelProps) -> impl IntoElement {
    let tabs = use_context::<TabsContext>().expect("TabsPanel 要放在 Tabs 里");
    let (current, labels) = (tabs.selected, tabs.labels);
    let shown = computed(move || current.get() == props.value.get());
    // 组件的根不能是 `when`:没选中时它仍占父级的一个 gap
    view()
        .style_when(move || !shown.get(), |style| style.hidden())
        .role(AccessibilityRole::TabPanel)
        .optional_label(move || labels.with(|all| all.get(&props.value.get()).cloned()))
        .child(when(shown, move || props.children))
}
