//! `Field` 一族:字段的布局、文字,以及控件与标签、说明、错误的关联。
//! 手感记录见 `components/field/craft.md`。
//!
//! ```ignore
//! Field::new("email")
//!     .child(FieldLabel::new("Work email").html_for("email-input"))
//!     .child(Input::new("email-input"))
//!     .child(FieldDescription::new("We never share it."))
//! ```
//!
//! 放进 `Field` 的控件在渲染时调 [`field_control`]:拿到标签、说明和悬停状态,
//! 同时登记"点标签时做什么"。`FieldLabel::html_for` 与控件的 id 相同即可关联。

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, Empty, FocusHandle, Global, GlobalElementId,
    InspectorElementId, LayoutId, MouseButton, Pixels, Role, SharedString,
    StyleRefinement, Window, WindowId, canvas, div, px, relative,
};

use crate::glyphs::{Glyph, glyph};
use crate::primitives::{TextExt as _, TextRole, Tier, Weight, ease};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, focus_ring, resolve_size};

/// `responsive` 的字段在组宽达到这个值时排成一行。
const RESPONSIVE_WIDTH: Pixels = px(448.);
/// 实心圆加感叹号(`circle-alert`),错误信息用。
pub(crate) const CIRCLE_ALERT: Glyph = Glyph::Custom(&[
    "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z",
    "M12 8v4",
    "M12 16h.01",
]);

type Activate = Rc<dyn Fn(&mut Window, &mut App)>;

/// 一个控件与指向它的标签之间要传的东西。
#[derive(Default)]
struct Linked {
    activate: Option<Activate>,
    label: Option<SharedString>,
    label_hovered: bool,
}

/// 按窗口和控件 id 关联,跨帧保留:标签常常画在控件后面。
#[derive(Default)]
struct Links(HashMap<(WindowId, ElementId), Linked>);

impl Global for Links {}

fn linked<'a>(id: &ElementId, window: &Window, cx: &'a mut App) -> &'a mut Linked {
    let key = (window.window_handle().window_id(), id.clone());
    cx.default_global::<Links>().0.entry(key).or_default()
}

/// 选择卡片里的控件:焦点、是否选中、点卡片时做什么。
type CardControls = Rc<RefCell<Vec<(FocusHandle, bool, Activate)>>>;

#[derive(Clone)]
struct Card {
    hovered: bool,
    controls: CardControls,
}

/// 子树里的部件和控件读到的设置。
#[derive(Clone, Default)]
struct Scope {
    invalid: bool,
    orientation: FieldOrientation,
    /// 实际排成了一行。
    horizontal: bool,
    has_content: bool,
    row_hovered: bool,
    card: Option<Card>,
    /// 本帧收集到的说明与错误文字;`Field` 外面是 `None`。
    described: Option<Rc<RefCell<Vec<SharedString>>>>,
    /// 上一帧收集到的,控件拿它做无障碍描述。
    description: Option<SharedString>,
    in_group: bool,
}

thread_local! {
    static SCOPE: RefCell<Scope> = RefCell::default();
}

fn current() -> Scope {
    SCOPE.with_borrow(Clone::clone)
}

/// 在子树渲染期间换上 `scope`。自身不产生布局节点。
struct Provide {
    scope: Scope,
    child: AnyElement,
}

fn provide(scope: Scope, child: impl IntoElement) -> Provide {
    Provide {
        scope,
        child: child.into_any_element(),
    }
}

impl Element for Provide {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let previous = SCOPE.replace(self.scope.clone());
        let layout = self.child.request_layout(window, cx);
        SCOPE.set(previous);
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// 控件从所在的 [`Field`] 和指向它的 [`FieldLabel`] 得到的信息。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldControl {
    /// 标签、所在的横向行或选择卡片正被悬停:可勾选的控件画悬停样式。
    pub hovered: bool,
    /// 在选择卡片里:`Enter` 也切换,焦点环由卡片画。
    pub in_card: bool,
    /// 横向且带 `FieldContent`:勾选框下移 2px 对齐第一行。
    pub first_line: bool,
    /// 指向它的标签文字,做可访问名称。
    pub label: Option<SharedString>,
    /// 字段里的说明与错误文字,做可访问描述。
    pub description: Option<SharedString>,
}

/// 控件在每次渲染时调用。`id` 与 [`FieldLabel::html_for`] 相同;`activate` 在点标签或卡片时执行;
/// `checked` 决定选择卡片是否画选中边框。控件自己的点击要 `stop_propagation`,否则卡片会再触发一次。
pub fn field_control(
    id: &ElementId,
    focus: &FocusHandle,
    checked: bool,
    activate: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> FieldControl {
    let activate: Activate = Rc::new(activate);
    let scope = current();
    let entry = linked(id, window, cx);
    entry.activate = Some(activate.clone());
    let (label, label_hovered) = (entry.label.clone(), entry.label_hovered);
    let card_hovered = scope.card.as_ref().is_some_and(|card| card.hovered);
    if let Some(card) = &scope.card {
        card.controls
            .borrow_mut()
            .push((focus.clone(), checked, activate));
    }
    FieldControl {
        hovered: label_hovered || scope.row_hovered || card_hovered,
        in_card: scope.card.is_some(),
        first_line: scope.horizontal && scope.has_content,
        label,
        description: scope.description,
    }
}

fn describe(text: impl FnOnce() -> SharedString) {
    SCOPE.with_borrow(|scope| {
        if let Some(described) = &scope.described {
            described.borrow_mut().push(text());
        }
    });
}

/// 字段的排列方向。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldOrientation {
    #[default]
    Vertical,
    Horizontal,
    /// 所在 [`FieldGroup`] 宽度达到 448px 时排成一行。
    Responsive,
}

struct FieldState {
    hovered: bool,
    wide: bool,
    description: Option<SharedString>,
}

/// 一个字段。
#[derive(IntoElement)]
pub struct Field {
    id: ElementId,
    orientation: FieldOrientation,
    invalid: bool,
    label: Option<SharedString>,
    has_content: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Field {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            orientation: FieldOrientation::default(),
            invalid: false,
            label: None,
            has_content: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn orientation(mut self, orientation: FieldOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// 只让标签变红;控件要另外设 `invalid`。
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// 给了名称才把字段当成一个分组报给读屏。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 横向字段里放标签与说明的那一列。用它而不是 `child`:字段因此改为顶部对齐。
    pub fn content(mut self, content: FieldContent) -> Self {
        self.has_content = true;
        self.children.push(content.into_any_element());
        self
    }
}

impl Styled for Field {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Field {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let outer = current();
        let state = window.use_keyed_state((self.id.clone(), "zx-field"), cx, |_, _| FieldState {
            hovered: false,
            wide: false,
            description: None,
        });
        let FieldState {
            hovered,
            wide,
            ref description,
        } = *state.read(cx);
        let responsive = self.orientation == FieldOrientation::Responsive && outer.in_group;
        let horizontal =
            self.orientation == FieldOrientation::Horizontal || (responsive && wide);
        let described = Rc::new(RefCell::new(Vec::new()));
        let scope = Scope {
            invalid: self.invalid,
            orientation: self.orientation,
            horizontal,
            has_content: self.has_content,
            row_hovered: horizontal && hovered && !window.last_input_was_touch(),
            card: outer.card,
            described: Some(described.clone()),
            description: description.clone(),
            in_group: false,
        };
        let gap = match (horizontal, resolve_size(None, cx)) {
            (true, ZxSize::Default) => 8.,
            _ => 4.,
        };

        let mut root = div()
            .id(self.id)
            .test_support()
            .relative()
            .w_full()
            .flex()
            .gap(px(gap))
            .when(!horizontal, |root| root.flex_col())
            .when(horizontal && self.has_content, |root| root.items_start())
            .when(horizontal && !self.has_content, |root| root.items_center())
            .when_some(self.label, |root, label| {
                root.role(Role::Group).aria_label(label)
            })
            .when(horizontal, |root| {
                let state = state.clone();
                root.on_hover(move |hovered, _, cx| {
                    state.update(cx, |state, cx| {
                        state.hovered = *hovered;
                        cx.notify();
                    })
                })
            })
            .when(responsive, |root| {
                let state = state.clone();
                root.child(
                    canvas(
                        move |bounds, window, cx| {
                            let wide = bounds.size.width >= RESPONSIVE_WIDTH;
                            if state.read(cx).wide != wide {
                                let state = state.clone();
                                window.defer(cx, move |_, cx| {
                                    state.update(cx, |state, cx| {
                                        state.wide = wide;
                                        cx.notify();
                                    })
                                });
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .left_0()
                    .top_0()
                    .w_full()
                    .h_0(),
                )
            })
            .children(self.children);
        root.style().refine(&self.style);

        // 说明与错误在子树渲染时才收集到,变了就补一帧让控件读到。
        let publish = canvas(
            move |_, window, cx| {
                let text = described.borrow().join(" ");
                let text = (!text.is_empty()).then(|| SharedString::from(text));
                if state.read(cx).description != text {
                    window.defer(cx, move |_, cx| {
                        state.update(cx, |state, cx| {
                            state.description = text;
                            cx.notify();
                        })
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0();
        provide(scope, root.child(publish))
    }
}

/// 一组字段:不画边框,子元素间距 12px。
#[derive(IntoElement, Default)]
pub struct FieldSet {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl FieldSet {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for FieldSet {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for FieldSet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FieldSet {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(px(12.))
            .children(self.children);
        root.style().refine(&self.style);
        root
    }
}

/// [`FieldLegend`] 的样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldLegendVariant {
    #[default]
    Legend,
    Label,
}

/// [`FieldSet`] 的标题,与下一个元素隔 4px。
#[derive(IntoElement)]
pub struct FieldLegend {
    text: SharedString,
    variant: FieldLegendVariant,
}

impl FieldLegend {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            variant: FieldLegendVariant::default(),
        }
    }

    pub fn variant(mut self, variant: FieldLegendVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for FieldLegend {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(None, cx);
        let colors = cx.zx().colors();
        let (role, weight, text) = match self.variant {
            FieldLegendVariant::Legend => (TextRole::Subtitle, Weight::Semibold, colors.foreground),
            FieldLegendVariant::Label => (TextRole::Body, Weight::Normal, colors.muted_foreground),
        };
        div()
            .debug_selector(|| "zx-field-legend".into())
            // 图例不参与 `FieldSet` 的 12px 间距,只隔 4px。
            .mb(px(-8.))
            .zx_text(role, size)
            .zx_weight(weight)
            .text_color(color(text))
            .child(self.text)
    }
}

/// 纵向排列多个字段;`responsive` 字段以它的宽度换向。
#[derive(IntoElement, Default)]
pub struct FieldGroup {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl FieldGroup {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for FieldGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for FieldGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FieldGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(12.))
            .children(self.children);
        root.style().refine(&self.style);
        let scope = Scope {
            in_group: true,
            ..current()
        };
        provide(scope, root)
    }
}

/// 横向字段里放标签与说明的那一列,用 [`Field::content`] 放进去。
#[derive(IntoElement, Default)]
pub struct FieldContent {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl FieldContent {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for FieldContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for FieldContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FieldContent {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(4.))
            .children(self.children);
        root.style().refine(&self.style);
        root
    }
}

/// 控件标签。[`Self::html_for`] 指向控件的 id:点标签聚焦或切换它。
/// [`Self::card`] 包住整个 [`Field`],变成选择卡片。
#[derive(IntoElement)]
pub struct FieldLabel {
    text: SharedString,
    card: Option<Field>,
    html_for: Option<ElementId>,
}

impl FieldLabel {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            card: None,
            html_for: None,
        }
    }

    /// 选择卡片:点卡片任意处等于点里面的控件。
    pub fn card(field: Field) -> Self {
        Self {
            text: SharedString::default(),
            card: Some(field),
            html_for: None,
        }
    }

    pub fn html_for(mut self, id: impl Into<ElementId>) -> Self {
        self.html_for = Some(id.into());
        self
    }
}

impl RenderOnce for FieldLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(field) = self.card {
            return choice_card(field, self.html_for, window, cx);
        }
        let scope = current();
        let size = resolve_size(None, cx);
        let colors = cx.zx().colors();
        let text_color = if scope.invalid {
            colors.destructive
        } else if scope.orientation == FieldOrientation::Horizontal {
            colors.foreground
        } else {
            colors.muted_foreground
        };
        let id: ElementId = match &self.html_for {
            Some(target) => (target.clone(), "zx-field-label").into(),
            None => (ElementId::from("zx-field-label"), self.text.clone()).into(),
        };

        if let Some(target) = &self.html_for {
            let entry = linked(target, window, cx);
            if entry.label.as_ref() != Some(&self.text) {
                entry.label = Some(self.text.clone());
                // 控件可能已经画过了,补一帧让它读到名称。
                window.defer(cx, |window, _| window.refresh());
            }
        }

        div()
            .id(id)
            .test_support()
            .debug_selector({
                let text = self.text.clone();
                move || format!("zx-field-label-{text}")
            })
            // 宽度随内容。
            .self_start()
            .max_w_full()
            .zx_text(TextRole::Body, size)
            .zx_weight(Weight::Normal)
            .text_color(color(text_color))
            .when_some(self.html_for, |label, target| {
                let hover_target = target.clone();
                label
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_hover(move |hovered, window, cx| {
                        linked(&hover_target, window, cx).label_hovered = *hovered;
                        window.refresh();
                    })
                    .on_click(move |_, window, cx| {
                        let activate = linked(&target, window, cx).activate.clone();
                        if let Some(activate) = activate {
                            activate(window, cx);
                        }
                    })
            })
            .child(self.text)
            .into_any_element()
    }
}

fn choice_card(
    field: Field,
    html_for: Option<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id: ElementId = (field.id.clone(), "zx-field-card").into();
    let hovered = window.use_keyed_state(id.clone(), cx, |_, _| false);
    let lit = *hovered.read(cx) && !window.last_input_was_touch();
    let controls = CardControls::default();
    let size = resolve_size(None, cx);
    let theme = cx.zx();
    let radius = px(theme.radii().container);
    let fill = color_alpha(theme.colors().hover, 0.);
    let fill = if lit {
        color(theme.colors().hover)
    } else {
        fill
    };
    let fill = ease((id.clone(), "fill"), fill, Tier::Fast, window, cx);
    let padding = match size {
        ZxSize::Default => 12.,
        ZxSize::Compact => 10.,
    };
    let scope = Scope {
        card: Some(Card {
            hovered: lit,
            controls: controls.clone(),
        }),
        ..current()
    };
    let target_controls = controls.clone();

    div()
        .id(id.clone())
        .test_support()
        .debug_selector({
            let id = field.id.clone();
            move || format!("zx-field-card-{id}")
        })
        .relative()
        .w_full()
        // 边框画在覆盖层里,这里只留出它的 1px。
        .p(px(padding + 1.))
        .rounded(radius)
        .bg(fill)
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        .on_hover(move |over, _, cx| {
            hovered.update(cx, |hovered, cx| {
                *hovered = *over;
                cx.notify();
            })
        })
        .on_click(move |_, window, cx| {
            let activate = match &html_for {
                Some(target) => linked(target, window, cx).activate.clone(),
                None => target_controls
                    .borrow()
                    .first()
                    .map(|(_, _, activate)| activate.clone()),
            };
            if let Some(activate) = activate {
                activate(window, cx);
            }
        })
        .child(provide(scope, field))
        // 排在字段后面渲染,这一帧里控件已经登记过了。
        .child(CardFrame { id, controls })
        .into_any_element()
}

/// 选择卡片的边框与整卡焦点环。
#[derive(IntoElement)]
struct CardFrame {
    id: ElementId,
    controls: CardControls,
}

impl RenderOnce for CardFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let controls = self.controls.borrow();
        let checked = controls.iter().any(|(_, checked, _)| *checked);
        let ringed = window.last_input_was_keyboard()
            && controls.iter().any(|(focus, _, _)| focus.is_focused(window));
        let theme = cx.zx();
        let radius = px(theme.radii().container);
        let border = if checked {
            color_alpha(theme.colors().foreground, 0.4)
        } else {
            color(theme.colors().border)
        };
        let border = ease((self.id, "border"), border, Tier::Fast, window, cx);
        div()
            .debug_selector(|| "zx-field-card-frame".into())
            .absolute()
            .top_0()
            .left_0()
            .w(relative(1.))
            .h(relative(1.))
            .border_1()
            .border_color(border)
            .rounded(radius)
            .when(ringed, |frame| {
                frame.child(
                    focus_ring(cx)
                        .debug_selector(|| "zx-field-card-ring".into())
                        .rounded(radius + px(1.)),
                )
            })
    }
}

/// 长得像标签、但不指向控件的标题。
#[derive(IntoElement)]
pub struct FieldTitle {
    text: SharedString,
}

impl FieldTitle {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for FieldTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .zx_text(TextRole::Body, resolve_size(None, cx))
            .zx_weight(Weight::Normal)
            .text_color(color(cx.zx().colors().foreground))
            .child(self.text)
    }
}

/// 说明文字;所在字段的控件用它做可访问描述。
#[derive(IntoElement)]
pub struct FieldDescription {
    text: SharedString,
    style: StyleRefinement,
}

impl FieldDescription {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for FieldDescription {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for FieldDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        describe(|| self.text.clone());
        let mut root = div()
            .debug_selector({
                let text = self.text.clone();
                move || format!("zx-field-description-{text}")
            })
            .zx_text(TextRole::Caption, resolve_size(None, cx))
            .zx_weight(Weight::Normal)
            .text_color(color(cx.zx().colors().muted_foreground));
        root.style().refine(&self.style);
        root.child(self.text)
    }
}

/// 分隔线,可带居中文字。
#[derive(IntoElement, Default)]
pub struct FieldSeparator {
    text: Option<SharedString>,
}

impl FieldSeparator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }
}

impl RenderOnce for FieldSeparator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(None, cx);
        let colors = cx.zx().colors();
        div()
            .debug_selector(|| "zx-field-separator".into())
            .relative()
            .w_full()
            .h(px(20.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(9.5))
                    .w_full()
                    .h(px(1.))
                    .bg(color(colors.border)),
            )
            .when_some(self.text, |root, text| {
                root.child(
                    div()
                        .debug_selector(|| "zx-field-separator-text".into())
                        .relative()
                        .px(px(8.))
                        .bg(color(colors.background))
                        .zx_text(TextRole::Caption, size)
                        .zx_weight(Weight::Normal)
                        .text_color(color(colors.muted_foreground))
                        .child(text),
                )
            })
    }
}

/// 错误信息。没有内容时不占任何位置,可以一直放在树里。
#[derive(IntoElement)]
pub struct FieldError {
    id: ElementId,
    messages: Vec<SharedString>,
    children: Vec<AnyElement>,
}

impl FieldError {
    /// 空字符串和重复的文字丢掉;可以直接传 `Option`。子元素优先于这里的文字。
    pub fn new(messages: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        let mut unique: Vec<SharedString> = Vec::new();
        for message in messages {
            let message = message.into();
            if !message.is_empty() && !unique.contains(&message) {
                unique.push(message);
            }
        }
        Self {
            id: "zx-field-error".into(),
            messages: unique,
            children: Vec::new(),
        }
    }

    /// 同一个父节点下放多个时用来区分。
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl ParentElement for FieldError {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FieldError {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            mut messages,
            children,
        } = self;
        if children.is_empty() && messages.is_empty() {
            return Empty.into_any_element();
        }
        let spoken: SharedString = messages.join(" ").into();
        if children.is_empty() {
            describe(|| spoken.clone());
        }
        let size = resolve_size(None, cx);
        let (icon, gap) = match size {
            ZxSize::Default => (14., 8.),
            ZxSize::Compact => (12., 4.),
        };
        let text = if !children.is_empty() {
            div().children(children)
        } else if messages.len() == 1 {
            div().child(messages.remove(0))
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .children(messages.into_iter().map(|message| div().child(message)))
        };

        div()
            .id(id)
            .test_support()
            .debug_selector(|| "zx-field-error".into())
            .role(Role::Alert)
            .aria_label(spoken)
            .flex()
            .items_start()
            .gap(px(gap))
            .zx_text(TextRole::Caption, size)
            .zx_weight(Weight::Normal)
            .text_color(color(cx.zx().colors().destructive))
            .child(
                div()
                    .debug_selector(|| "zx-field-error-icon".into())
                    .flex_shrink_0()
                    .mt(px(1.))
                    .child(glyph(CIRCLE_ALERT).stroke_width(2.).size(px(icon))),
            )
            .child(text.min_w_0())
            .into_any_element()
    }
}
