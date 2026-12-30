//! `AskUserQuestions`:一次问一题的问卷卡片,单选、多选、自定义回答和自由输入。
//! 手感记录见 `components/ask-user-questions/craft.md`。
//!
//! ```ignore
//! AskUserQuestions::new("survey", [AskUserQuestion::new("Pick a plan")
//!     .option(AskUserOption::new("Free"))
//!     .option(AskUserOption::new("Team"))])
//!     .on_complete(|answers, _, _| {})
//! ```
//!
//! gpui 的 div 不能缩放:提交箭头和页脚按钮进出只有淡入淡出。

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use gpui_kit::base::input::{
    Enter, IndentInline, InputAccessibility, InputBase, InputBaseState, MoveDown, MoveUp,
    OutdentInline, TextareaMode, TextareaState,
};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Entity, FocusHandle, Focusable as _, FontWeight, Global,
    HighlightStyle, KeyDownEvent, KeystrokeEvent, MouseButton, Pixels, Role, SharedString,
    StyledText, Toggled, WeakEntity, Window, div, px,
};

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::glyphs::{Glyph, glyph};
use crate::input::{TOUCH_FONT, TextSync, sync_text, use_text};
use crate::kbd::is_mac_platform;
use crate::primitives::{
    Group, Highlight, Layout, MONO, Merge, TextExt as _, TextRole, Tier, Weight, ease, layout_group,
    layout_item,
};
use crate::region::region;
use crate::selection::{child_id, focus_ring_layer, measure, weighted_text};
use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size, scoped};

/// 一个选项。没有 `id` 时用 `o-{下标}`。
#[derive(Clone, Debug, Default)]
pub struct AskUserOption {
    id: Option<SharedString>,
    title: SharedString,
    description: Option<SharedString>,
}

impl AskUserOption {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// 选项标题与描述的排法。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AskUserLayout {
    #[default]
    Inline,
    Stacked,
}

/// 序号在哪一侧。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AskUserChipPosition {
    #[default]
    Right,
    Left,
}

type Validate = Rc<dyn Fn(&str) -> Option<SharedString>>;

/// 一个问题。没有 `id` 时用 `q-{下标}`。
#[derive(Clone, Default)]
pub struct AskUserQuestion {
    id: Option<SharedString>,
    title: SharedString,
    options: Vec<AskUserOption>,
    multi_select: bool,
    allow_other: bool,
    other_placeholder: Option<SharedString>,
    free_text: bool,
    single_line: bool,
    free_text_placeholder: Option<SharedString>,
    validate: Option<Validate>,
    next_label: Option<SharedString>,
    unskippable: bool,
    layout: AskUserLayout,
    chip: AskUserChipPosition,
}

impl AskUserQuestion {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn option(mut self, option: AskUserOption) -> Self {
        self.options.push(option);
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = AskUserOption>) -> Self {
        self.options.extend(options);
        self
    }

    pub fn multi_select(mut self, multi: bool) -> Self {
        self.multi_select = multi;
        self
    }

    /// 选项后追加一行自定义回答。
    pub fn allow_other(mut self, allow: bool) -> Self {
        self.allow_other = allow;
        self
    }

    pub fn other_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.other_placeholder = Some(placeholder.into());
        self
    }

    /// 整题只有一个文本框,忽略选项。
    pub fn free_text(mut self, free: bool) -> Self {
        self.free_text = free;
        self
    }

    /// 默认多行;`false` 时 Enter 直接提交。
    pub fn free_text_multiline(mut self, multiline: bool) -> Self {
        self.single_line = !multiline;
        self
    }

    pub fn free_text_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.free_text_placeholder = Some(placeholder.into());
        self
    }

    /// 提交时校验去掉首尾空白的文字,返回错误信息则留在本题。
    pub fn free_text_validate(
        mut self,
        validate: impl Fn(&str) -> Option<SharedString> + 'static,
    ) -> Self {
        self.validate = Some(Rc::new(validate));
        self
    }

    /// 提交按钮文字;默认末题 `Finish`、其余 `Continue`。
    pub fn next_label(mut self, label: impl Into<SharedString>) -> Self {
        self.next_label = Some(label.into());
        self
    }

    /// 默认可跳过。
    pub fn skippable(mut self, skippable: bool) -> Self {
        self.unskippable = !skippable;
        self
    }

    pub fn layout(mut self, layout: AskUserLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn chip_position(mut self, chip: AskUserChipPosition) -> Self {
        self.chip = chip;
        self
    }

    fn option_id(&self, index: usize) -> SharedString {
        self.options[index]
            .id
            .clone()
            .unwrap_or_else(|| format!("o-{index}").into())
    }
}

/// 一题的回答。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AskUserAnswer {
    pub question_id: SharedString,
    pub selected_ids: Vec<SharedString>,
    pub other_text: Option<SharedString>,
    pub skipped: bool,
}

impl AskUserAnswer {
    fn filled(&self) -> bool {
        self.other_text
            .as_ref()
            .is_some_and(|text| !text.trim().is_empty())
    }

    fn trimmed(&self) -> Option<SharedString> {
        self.other_text
            .as_ref()
            .map(|text| text.trim())
            .filter(|text| !text.is_empty())
            .map(|text| text.to_string().into())
    }
}

/// 问题 id → 回答。
pub type AskUserAnswers = BTreeMap<SharedString, AskUserAnswer>;

type AnswersHandler = Rc<dyn Fn(&AskUserAnswers, &mut Window, &mut App)>;
type IndexHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type SkipHandler = Rc<dyn Fn(&str, usize, &mut Window, &mut App)>;

/// 问卷卡片。
#[derive(IntoElement)]
pub struct AskUserQuestions {
    id: ElementId,
    questions: Rc<[AskUserQuestion]>,
    current_index: Option<usize>,
    default_current_index: usize,
    answers: Option<AskUserAnswers>,
    default_answers: AskUserAnswers,
    skip_label: SharedString,
    size: Option<ZxSize>,
    on_current_index_change: Option<IndexHandler>,
    on_answers_change: Option<AnswersHandler>,
    on_complete: Option<AnswersHandler>,
    on_skip: Option<SkipHandler>,
}

impl AskUserQuestions {
    pub fn new(
        id: impl Into<ElementId>,
        questions: impl IntoIterator<Item = AskUserQuestion>,
    ) -> Self {
        Self {
            id: id.into(),
            questions: questions.into_iter().collect(),
            current_index: None,
            default_current_index: 0,
            answers: None,
            default_answers: AskUserAnswers::new(),
            skip_label: "Skip".into(),
            size: None,
            on_current_index_change: None,
            on_answers_change: None,
            on_complete: None,
            on_skip: None,
        }
    }

    /// 受控的当前题号,越界时夹到合法范围。
    pub fn current_index(mut self, index: usize) -> Self {
        self.current_index = Some(index);
        self
    }

    pub fn default_current_index(mut self, index: usize) -> Self {
        self.default_current_index = index;
        self
    }

    pub fn on_current_index_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_current_index_change = Some(Rc::new(handler));
        self
    }

    /// 受控的回答。
    pub fn answers(mut self, answers: AskUserAnswers) -> Self {
        self.answers = Some(answers);
        self
    }

    pub fn default_answers(mut self, answers: AskUserAnswers) -> Self {
        self.default_answers = answers;
        self
    }

    pub fn on_answers_change(
        mut self,
        handler: impl Fn(&AskUserAnswers, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_answers_change = Some(Rc::new(handler));
        self
    }

    /// 答完末题后调用。
    pub fn on_complete(
        mut self,
        handler: impl Fn(&AskUserAnswers, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_complete = Some(Rc::new(handler));
        self
    }

    pub fn on_skip(
        mut self,
        handler: impl Fn(&str, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_skip = Some(Rc::new(handler));
        self
    }

    pub fn skip_label(mut self, label: impl Into<SharedString>) -> Self {
        self.skip_label = label.into();
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

/// 页脚按钮,下标对应 [`State::actions`]。
const BACK: usize = 0;
const SKIP: usize = 1;
const SUBMIT: usize = 2;

struct State {
    index: usize,
    answers: AskUserAnswers,
    error: Option<SharedString>,
    /// 上一次画出的题。
    shown: Option<usize>,
    /// 换题后把焦点放到第一行。
    restore: bool,
    hovered: Option<usize>,
    /// 当前高亮跟随的键盘焦点行。
    lit: Option<usize>,
    rows: Vec<FocusHandle>,
    bounds: Vec<Rc<Cell<Bounds<Pixels>>>>,
    /// 当前题的文本框。
    field: Option<Entity<InputBaseState<TextareaMode>>>,
    /// 页脚里在场或正在退场的按钮。
    actions: [bool; 3],
    footer: [Layout; 2],
}

impl State {
    fn answer(&self, id: &SharedString) -> AskUserAnswer {
        self.answers
            .get(id)
            .cloned()
            .unwrap_or_else(|| AskUserAnswer {
                question_id: id.clone(),
                ..AskUserAnswer::default()
            })
    }
}

struct Ctx {
    state: Entity<State>,
    card: FocusHandle,
    questions: Rc<[AskUserQuestion]>,
    on_current_index_change: Option<IndexHandler>,
    on_answers_change: Option<AnswersHandler>,
    on_complete: Option<AnswersHandler>,
    on_skip: Option<SkipHandler>,
}

impl Ctx {
    fn index(&self, cx: &App) -> usize {
        self.state
            .read(cx)
            .index
            .min(self.questions.len().saturating_sub(1))
    }

    fn question_id(&self, index: usize) -> SharedString {
        self.questions[index]
            .id
            .clone()
            .unwrap_or_else(|| format!("q-{index}").into())
    }

    /// 当前题号、题目和回答。写入总基于最新值,连续快速操作不丢。
    fn current(&self, cx: &App) -> (usize, &AskUserQuestion, AskUserAnswer) {
        let index = self.index(cx);
        let answer = self.state.read(cx).answer(&self.question_id(index));
        (index, &self.questions[index], answer)
    }

    fn write(&self, answer: AskUserAnswer, window: &mut Window, cx: &mut App) {
        let answers = self.state.update(cx, |state, cx| {
            state.answers.insert(answer.question_id.clone(), answer);
            cx.notify();
            state.answers.clone()
        });
        if let Some(handler) = &self.on_answers_change {
            handler(&answers, window, cx);
        }
    }

    fn go(&self, next: usize, window: &mut Window, cx: &mut App) {
        // 只有焦点环正显示着(键盘操作)才把焦点带到新题。
        let keyboard = window.last_input_was_keyboard();
        self.state.update(cx, |state, cx| {
            state.restore = keyboard && state.rows.iter().any(|row| row.is_focused(window));
            state.index = next;
            state.error = None;
            state.hovered = None;
            cx.notify();
        });
        if let Some(handler) = &self.on_current_index_change {
            handler(next, window, cx);
        }
    }

    fn advance(&self, from: usize, window: &mut Window, cx: &mut App) {
        if from + 1 < self.questions.len() {
            self.go(from + 1, window, cx);
        } else if let Some(handler) = &self.on_complete {
            let answers = self.state.read(cx).answers.clone();
            handler(&answers, window, cx);
        }
    }

    fn select(&self, option: usize, window: &mut Window, cx: &mut App) {
        let (index, question, mut answer) = self.current(cx);
        if question.free_text || option >= question.options.len() {
            return;
        }
        let id = question.option_id(option);
        answer.skipped = false;
        if question.multi_select {
            match answer.selected_ids.iter().position(|other| *other == id) {
                Some(at) => {
                    answer.selected_ids.remove(at);
                }
                None => answer.selected_ids.push(id),
            }
            self.write(answer, window, cx);
            return;
        }
        if !answer.filled() {
            answer.other_text = None;
        }
        answer.selected_ids = vec![id];
        self.write(answer, window, cx);
        self.advance(index, window, cx);
    }

    fn submit(&self, window: &mut Window, cx: &mut App) {
        let (index, question, mut answer) = self.current(cx);
        let text = answer.trimmed();
        answer.skipped = false;
        if question.multi_select && !question.free_text {
            if answer.selected_ids.is_empty() && text.is_none() {
                return;
            }
        } else {
            let Some(value) = &text else {
                return;
            };
            if question.free_text
                && let Some(error) = question.validate.as_ref().and_then(|check| check(value))
            {
                self.state.update(cx, |state, cx| {
                    state.error = Some(error);
                    cx.notify();
                });
                return;
            }
            answer.selected_ids.clear();
        }
        answer.other_text = text;
        self.write(answer, window, cx);
        self.advance(index, window, cx);
    }

    fn skip(&self, window: &mut Window, cx: &mut App) {
        let (index, question, mut answer) = self.current(cx);
        if self.questions.len() < 2 || question.unskippable {
            return;
        }
        answer.skipped = true;
        let id = answer.question_id.clone();
        self.write(answer, window, cx);
        if let Some(handler) = &self.on_skip {
            handler(&id, index, window, cx);
        }
        self.advance(index, window, cx);
    }

    fn back(&self, window: &mut Window, cx: &mut App) {
        let index = self.index(cx);
        if self.questions.len() > 1 && index > 0 {
            self.go(index - 1, window, cx);
        }
    }

    fn type_text(&self, value: &str, window: &mut Window, cx: &mut App) {
        let (_, question, mut answer) = self.current(cx);
        if answer.other_text.as_deref().unwrap_or_default() == value {
            return;
        }
        if !question.multi_select && !question.free_text && !value.trim().is_empty() {
            answer.selected_ids.clear();
        }
        answer.other_text = Some(value.to_string().into());
        answer.skipped = false;
        if question.free_text {
            self.state.update(cx, |state, _| state.error = None);
        }
        self.write(answer, window, cx);
    }

    /// 移到第 `row` 行:选项行拿焦点,自定义行聚焦文本框。
    fn focus_row(&self, row: usize, window: &mut Window, cx: &mut App) {
        let state = self.state.read(cx);
        let handle = match state.rows.get(row) {
            Some(handle) => handle.clone(),
            None => match &state.field {
                Some(field) => field.focus_handle(cx),
                None => return,
            },
        };
        window.focus(&handle, cx);
    }
}

/// 挂载顺序;数字键只由其中一个实例响应。
#[derive(Default)]
struct Instances(Vec<(WeakEntity<Keys>, FocusHandle)>);

impl Global for Instances {}

struct Keys {
    ctx: Option<Rc<Ctx>>,
    _subscription: gpui_kit::Subscription,
}

/// 应当响应数字键的实例:含焦点的那个;焦点在包住若干实例的元素上时取其中最后挂载的,
/// 否则取最后挂载的。
fn responder(window: &Window, cx: &mut App) -> Option<FocusHandle> {
    let instances = cx.default_global::<Instances>();
    instances.0.retain(|(keys, _)| keys.upgrade().is_some());
    let cards: Vec<FocusHandle> = instances.0.iter().map(|(_, card)| card.clone()).collect();
    let focused = window.focused(cx);
    let pick = |test: &dyn Fn(&FocusHandle) -> bool| cards.iter().rev().find(|c| test(c)).cloned();
    pick(&|card| card.contains_focused(window, cx))
        .or_else(|| {
            let focused = focused.as_ref()?;
            pick(&|card| focused.contains(card, window))
        })
        .or_else(|| cards.last().cloned())
}

fn digits(id: ElementId, ctx: &Rc<Ctx>, window: &mut Window, cx: &mut App) {
    let card = ctx.card.clone();
    let keys = window.use_keyed_state(id, cx, |window, cx| {
        let owner = window.window_handle();
        let weak = cx.weak_entity();
        cx.default_global::<Instances>().0.push((weak, card));
        Keys {
            ctx: None,
            _subscription: cx.observe_keystrokes(
                move |this: &mut Keys, event: &KeystrokeEvent, window, cx| {
                    if window.window_handle() == owner {
                        this.digit(event, window, cx);
                    }
                },
            ),
        }
    });
    keys.update(cx, |keys, _| keys.ctx = Some(ctx.clone()));
}

impl Keys {
    fn digit(&mut self, event: &KeystrokeEvent, window: &mut Window, cx: &mut App) {
        let Some(ctx) = &self.ctx else {
            return;
        };
        let key = event.keystroke.key.as_bytes();
        if key.len() != 1
            || !matches!(key[0], b'1'..=b'9')
            || event.keystroke.modifiers.modified()
            || event.action.is_some()
            || window.default_prevented()
            || event.context_stack.iter().any(|c| c.contains("Input"))
            || responder(window, cx).as_ref() != Some(&ctx.card)
        {
            return;
        }
        let number = usize::from(key[0] - b'1');
        let (_, question, _) = ctx.current(cx);
        if question.free_text {
            return;
        }
        if number < question.options.len() {
            ctx.select(number, window, cx);
        } else if number == question.options.len() && question.allow_other {
            ctx.focus_row(number, window, cx);
        } else {
            return;
        }
        window.prevent_default();
    }
}

impl RenderOnce for AskUserQuestions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| ask(self, window, cx))
    }
}

/// 视口不小于它时用宽版内边距,并显示页脚图标与键帽。
const WIDE: f32 = 640.0;

fn ask(props: AskUserQuestions, window: &mut Window, cx: &mut App) -> AnyElement {
    let AskUserQuestions {
        id,
        questions,
        current_index,
        default_current_index,
        answers,
        default_answers,
        skip_label,
        size,
        on_current_index_change,
        on_answers_change,
        on_complete,
        on_skip,
    } = props;
    let zx = resolve_size(size, cx);
    let compact = zx == ZxSize::Compact;
    let wide = window.viewport_size().width >= px(WIDE);
    let by = |default: f32, small: f32| if compact { small } else { default };
    let inline = match (compact, wide) {
        (false, false) => 16.0,
        (false, true) => 20.0,
        (true, false) => 14.0,
        (true, true) => 16.0,
    };
    let radius = cx.zx().radii().container;
    let colors = cx.zx().colors();
    let (surface, border, muted, foreground, destructive) = (
        color(colors.surface(3)),
        color(colors.border),
        color(colors.muted_foreground),
        color(colors.foreground),
        color(colors.destructive),
    );

    let card = window
        .use_keyed_state("zx-ask-card", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let shell = div()
        .id(id.clone())
        .test_support()
        .debug_selector(|| "zx-ask".into())
        .w_full()
        .max_w(px(520.))
        .flex()
        .flex_col()
        .overflow_hidden()
        .bg(surface)
        .border_1()
        .border_color(border)
        .rounded(px(radius));

    if questions.is_empty() {
        return shell
            .p(px(20.))
            .zx_text(TextRole::Body, zx)
            .text_color(muted)
            .child("No questions.")
            .into_any_element();
    }

    let state = window.use_keyed_state("zx-ask-state", cx, |_, _| State {
        index: default_current_index,
        answers: default_answers,
        error: None,
        shown: None,
        restore: false,
        hovered: None,
        lit: None,
        rows: Vec::new(),
        bounds: Vec::new(),
        field: None,
        actions: [false; 3],
        footer: [Layout::new(), Layout::new()],
    });
    state.update(cx, |state, _| {
        if let Some(index) = current_index {
            state.index = index;
        }
        if let Some(answers) = answers {
            state.answers = answers;
        }
    });
    let ctx = Rc::new(Ctx {
        state: state.clone(),
        card: card.clone(),
        questions: questions.clone(),
        on_current_index_change,
        on_answers_change,
        on_complete,
        on_skip,
    });
    digits("zx-ask-keys".into(), &ctx, window, cx);

    let index = ctx.index(cx);
    let count = questions.len();
    let question = &questions[index];
    let qid = ctx.question_id(index);
    let answer = state.read(cx).answer(&qid);
    let other = question.allow_other && !question.free_text;
    let text_mode = question.free_text;
    let multi = question.multi_select && !text_mode;
    let changed = state.read(cx).shown != Some(index);
    if changed {
        state.update(cx, |state, _| {
            state.shown = Some(index);
            state.error = None;
            state.hovered = None;
            state.lit = None;
        });
    }

    // 行焦点:整组只占一个 Tab 停靠点。
    let row_count = if text_mode { 0 } else { question.options.len() };
    let tab_stop = (0..row_count)
        .find(|&i| answer.selected_ids.contains(&question.option_id(i)))
        .unwrap_or(0);
    state.update(cx, |state, cx| {
        state.rows.truncate(row_count);
        while state.rows.len() < row_count {
            state.rows.push(cx.focus_handle());
        }
        while state.bounds.len() < row_count {
            state.bounds.push(Rc::default());
        }
        for (i, row) in state.rows.iter_mut().enumerate() {
            *row = row.clone().tab_stop(i == tab_stop);
        }
    });

    // 文本框:每题一份,换题即复位。
    let field = (text_mode || other).then(|| {
        let initial = answer.other_text.clone().unwrap_or_default();
        let holder = use_text::<TextareaMode>(
            child_id(&id, format!("zx-ask-field-{qid}")),
            window,
            cx,
            move |window, cx| {
                TextareaState::new(window, cx)
                    .auto_grow(1, 200)
                    .default_value(initial)
            },
        );
        let placeholder: SharedString = if text_mode {
            question
                .free_text_placeholder
                .clone()
                .unwrap_or_else(|| "Type your answer…".into())
        } else {
            question
                .other_placeholder
                .clone()
                .unwrap_or_else(|| "Type your own answer…".into())
        };
        let name = if text_mode {
            question.title.clone()
        } else {
            placeholder.clone()
        };
        let typing = ctx.clone();
        let accessibility = InputAccessibility::new(Some(Role::MultilineTextInput))
            .with_label(Some(name))
            .with_placeholder(Some(placeholder.clone()));
        sync_text(
            &holder,
            TextSync {
                value: Some(answer.other_text.clone().unwrap_or_default()),
                placeholder,
                disabled: false,
                read_only: false,
                accessibility,
                on_change: Some(Rc::new(move |value, window, cx| {
                    typing.type_text(value, window, cx)
                })),
                on_submit: None,
                on_blur: None,
            },
            window,
            cx,
        );
        holder.read(cx).state.clone()
    });
    state.update(cx, |state, _| state.field = field.clone());

    if changed {
        let restore = state.update(cx, |state, _| std::mem::take(&mut state.restore));
        let target = match &field {
            Some(field) if text_mode => Some(field.focus_handle(cx)),
            _ if restore => state.read(cx).rows.first().cloned(),
            _ => None,
        };
        if let Some(target) = target {
            window.defer(cx, move |window, cx| window.focus(&target, cx));
        }
    }

    let counter = div()
        .pt(px(if wide { by(16., 12.) } else { by(14., 10.) }))
        .pb(px(by(8., 6.)))
        .px(px(inline))
        .zx_text(TextRole::Caption, zx)
        .text_color(muted)
        .debug_selector(|| "zx-ask-counter".into())
        .child(format!("Question {} of {count}", index + 1));

    let back = count > 1 && index > 0;
    let skip = count > 1 && !question.unskippable;
    let submit = multi || text_mode;
    let wanted = [back, skip, submit];
    let footer_shown = state.update(cx, |state, _| {
        for (present, want) in state.actions.iter_mut().zip(wanted) {
            *present |= want;
        }
        state.actions
    });
    let has_footer = footer_shown.contains(&true);

    let body = match &field {
        Some(field) if text_mode => free_field(&ctx, question, &answer, field, zx, window, cx),
        _ => rows(&ctx, index, &answer, field.as_ref(), zx, window, cx),
    };
    let heading = div()
        .id("zx-ask-title")
        .role(Role::Heading)
        .aria_level(3)
        .aria_label(question.title.clone())
        .zx_text(TextRole::Title, zx)
        .zx_weight(Weight::Semibold)
        .text_color(foreground)
        .debug_selector(|| "zx-ask-title".into())
        .child(question.title.clone());
    let content = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .px(px(inline))
        .pb(px(if has_footer {
            4.0
        } else if wide {
            by(12., 10.)
        } else {
            by(10., 8.)
        }))
        .debug_selector(|| "zx-ask-question".into())
        .child(heading)
        .child(body);

    let footer = has_footer.then(|| {
        let error = state.read(cx).error.clone();
        let layouts = state.read(cx).footer.clone();
        let bleed = if wide { 12.0 } else { 8.0 };
        let can_submit = if text_mode {
            answer.filled()
        } else {
            !answer.selected_ids.is_empty() || answer.filled()
        };
        let label = question.next_label.clone().unwrap_or_else(|| {
            if index + 1 == count {
                "Finish".into()
            } else {
                "Continue".into()
            }
        });
        let item = |slot: usize, button: AnyElement| {
            let state = state.clone();
            layout_item(
                &layouts[usize::from(slot != BACK)],
                slot,
                div().flex().flex_none().child(button),
            )
            .leaving(!wanted[slot])
            .on_left(move |_, cx| {
                state.update(cx, |state, cx| {
                    state.actions[slot] = false;
                    cx.notify();
                })
            })
        };
        let back_item = footer_shown[BACK].then(|| {
            let ctx = ctx.clone();
            let button = Button::new("zx-ask-back")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .text("Back")
                .on_click(move |_, window, cx| ctx.back(window, cx))
                .when(wide, |button| button.leading_icon(Glyph::ArrowLeft));
            item(BACK, button.into_any_element())
        });
        let skip_item = footer_shown[SKIP].then(|| {
            let ctx = ctx.clone();
            let button = Button::new("zx-ask-skip")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .text(skip_label)
                .on_click(move |_, window, cx| ctx.skip(window, cx))
                .when(wide, |button| button.trailing_icon(Glyph::ArrowRight));
            item(SKIP, button.into_any_element())
        });
        let submit_item = footer_shown[SUBMIT].then(|| {
            let ctx = ctx.clone();
            let cap = color(cx.zx().colors().background).opacity(0.15);
            let button = Button::new("zx-ask-submit")
                .size(ButtonSize::Compact)
                .text(label.clone())
                .label(label)
                .disabled(!can_submit)
                .on_click(move |_, window, cx| ctx.submit(window, cx))
                .when(wide, |button| {
                    button.child(
                        div()
                            .flex()
                            .items_center()
                            .h(px(18.))
                            .ml(px(6.))
                            .px(px(4.))
                            .rounded(px(2.))
                            .bg(cap)
                            .font_family(MONO)
                            .zx_text(TextRole::Micro, zx)
                            .child(if is_mac_platform(cx) {
                                "⌘↵"
                            } else {
                                "⌃↵"
                            }),
                    )
                });
            item(SUBMIT, button.into_any_element())
        });
        let start = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(8.))
            .ml(px(-bleed))
            .children(back_item)
            .children(error.map(|error| {
                div()
                    .id("zx-ask-error")
                    .test_support()
                    .debug_selector(|| "zx-ask-error".into())
                    .role(Role::Alert)
                    .aria_label(error.clone())
                    .min_w_0()
                    .px(px(if wide { 12. } else { 8. }))
                    .zx_text(TextRole::Caption, zx)
                    .text_color(destructive)
                    .child(error)
            }));
        let end = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .mr(px(-bleed))
            .children(skip_item)
            .children(submit_item);
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .pt(px(4.))
            .pb(px(by(8., 6.)))
            .px(px(inline))
            .debug_selector(|| "zx-ask-footer".into())
            .child(layout_group(&layouts[0], &back, start))
            .child(layout_group(&layouts[1], &(skip, submit), end))
    });

    let keys = ctx.clone();
    let shell = shell
        .track_focus(&card)
        .capture_key_down(move |event: &KeyDownEvent, window, cx| {
            // ⌘/Ctrl+Enter 在卡内任意处提交,聚焦的按钮和行不再响应。
            if !submit || event.keystroke.key != "enter" || !event.keystroke.modifiers.secondary(cx) {
                return;
            }
            let composing = keys
                .state
                .read(cx)
                .field
                .as_ref()
                .is_some_and(|field| field.read(cx).is_composing());
            if !composing {
                window.prevent_default();
                cx.stop_propagation();
                keys.submit(window, cx);
            }
        })
        .child(counter)
        .child(
            region("zx-ask-region", true, content)
                .tier(Tier::Slow)
                .solid(),
        )
        .children(footer);
    scoped(shell).size(zx).surface(3).into_any_element()
}

/// 文本框:无边框无内边距。组字期间的 Enter 归输入法。
fn editor(
    ctx: &Rc<Ctx>,
    question: &AskUserQuestion,
    field: &Entity<InputBaseState<TextareaMode>>,
    zx: ZxSize,
    window: &Window,
    cx: &App,
) -> InputBase {
    let focus = field.focus_handle(cx);
    let free = question.free_text;
    let multi = question.multi_select && !free;
    let single_line = free && question.single_line;
    let rows = if free { 0 } else { question.options.len() };
    let (enter, up, down) = (ctx.clone(), ctx.clone(), ctx.clone());
    let (composer, above, below) = (field.clone(), field.clone(), field.clone());
    InputBase::new("zx-ask-editor")
        .semantic_owner(field.entity_id())
        .focused(focus.is_focused(window))
        .flex()
        .w_full()
        .min_w_0()
        .zx_text(TextRole::Body, zx)
        .zx_weight(Weight::Normal)
        .text_color(color(cx.zx().colors().foreground))
        .when(window.last_input_was_touch(), |frame| {
            frame.text_size(px(TOUCH_FONT))
        })
        .capture_action(move |action: &Enter, window, cx| {
            if composer.read(cx).is_composing() {
                cx.stop_propagation();
                return;
            }
            // 多选与多行自由输入里,单独的 Enter 是换行。
            let submits = action.secondary
                || single_line
                || (!free && !multi && !action.shift);
            if submits {
                cx.stop_propagation();
                enter.submit(window, cx);
            }
        })
        .capture_action(move |_: &MoveUp, window, cx| {
            let state = above.read(cx);
            if rows > 0 && state.cursor() == 0 && state.selected_range().is_empty() {
                cx.stop_propagation();
                up.focus_row(rows - 1, window, cx);
            }
        })
        .capture_action(move |_: &MoveDown, window, cx| {
            let state = below.read(cx);
            if rows > 0
                && state.cursor() == state.text().len()
                && state.selected_range().is_empty()
            {
                cx.stop_propagation();
                down.focus_row(0, window, cx);
            }
        })
        .capture_action(|_: &IndentInline, window, cx| {
            cx.stop_propagation();
            window.focus_next(cx);
        })
        .capture_action(|_: &OutdentInline, window, cx| {
            cx.stop_propagation();
            window.focus_prev(cx);
        })
        .child(field.clone())
}

/// 整题一个文本框。
#[allow(clippy::too_many_arguments)]
fn free_field(
    ctx: &Rc<Ctx>,
    question: &AskUserQuestion,
    answer: &AskUserAnswer,
    field: &Entity<InputBaseState<TextareaMode>>,
    zx: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let compact = zx == ZxSize::Compact;
    let (bleed, pad_y) = if compact { (10., 8.) } else { (12., 10.) };
    let min = if !question.single_line {
        76.
    } else if compact {
        32.
    } else {
        40.
    };
    let focus = field.focus_handle(cx);
    let focused = focus.is_focused(window);
    let filled = answer.filled();
    let colors = cx.zx().colors();
    let (hover, active, surface, border) = (
        color(colors.hover),
        color(colors.active),
        color(colors.surface(3)),
        color(colors.border),
    );
    let radius = cx.zx().radii().item;
    let target = field.downgrade();
    let frame = editor(ctx, question, field, zx, window, cx);
    div()
        .id("zx-ask-free")
        .debug_selector(|| "zx-ask-free".into())
        .mt(px(4.))
        .mx(px(-bleed))
        .px(px(bleed - 1.))
        .py(px(pad_y - 1.))
        .min_h(px(min))
        .rounded(px(radius))
        .border_1()
        .border_color(border.opacity(0.))
        .cursor_text()
        .map(|area| {
            if filled {
                area.bg(active)
            } else if focused {
                area.bg(surface).border_color(border)
            } else {
                area.hover(move |area| area.bg(hover))
            }
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            let _ = target.update(cx, |field, cx| field.focus(window, cx));
            window.prevent_default();
        })
        .child(frame)
        .into_any_element()
}

/// 序号位:数字(单选)或方框(多选),单选高亮时盖上提交箭头。
struct Chip {
    number: usize,
    selected: bool,
    multi: bool,
}

/// 固定 28×28 / 24×24 的序号位。
fn chip_slot(chip: &Chip, opacity: f32, zx: ZxSize, cx: &App) -> gpui_kit::Div {
    let (slot, inner) = match zx {
        ZxSize::Default => (28., 20.),
        ZxSize::Compact => (24., 18.),
    };
    let colors = cx.zx().colors();
    let (muted, foreground, background, border) = (
        color(colors.muted_foreground),
        color(colors.foreground),
        color(colors.background),
        color(colors.border),
    );
    let radius = cx.zx().radii().item;
    let &Chip {
        number,
        selected,
        multi,
    } = chip;
    div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(slot))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(inner))
                .zx_text(TextRole::Micro, zx)
                .opacity(opacity)
                .map(|mark| {
                    if selected {
                        mark.zx_weight(Weight::Semibold)
                    } else {
                        mark.zx_weight(Weight::Normal)
                    }
                })
                .map(|mark| match (multi, selected) {
                    (false, false) => mark.text_color(muted),
                    (false, true) => mark.text_color(foreground),
                    (true, false) => mark
                        .rounded(px(radius))
                        .border_1()
                        .border_color(border)
                        .text_color(muted),
                    (true, true) => mark
                        .rounded(px(radius))
                        .bg(foreground)
                        .text_color(background),
                })
                .child(number.to_string()),
        )
}

/// 提交箭头,铺满它所在的序号位。
fn arrow(opacity: f32, cx: &App) -> gpui_kit::Div {
    let colors = cx.zx().colors();
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(cx.zx().radii().item))
        .bg(color(colors.foreground))
        .text_color(color(colors.background))
        .opacity(opacity)
        .child(glyph(Glyph::ArrowRight).stroke_width(2.).size(px(14.)))
}

/// 标题与描述。行内排法是同一段落;另铺一份不可见的 semibold 标题占位,选中加粗不改变布局。
fn row_text(
    option: &AskUserOption,
    selected: bool,
    layout: AskUserLayout,
    zx: ZxSize,
    cx: &App,
) -> gpui_kit::Div {
    let colors = cx.zx().colors();
    let (foreground, muted) = (color(colors.foreground), color(colors.muted_foreground));
    let column = div()
        .flex_1()
        .min_w_0()
        .zx_text(TextRole::Body, zx)
        .zx_weight(Weight::Normal)
        .text_color(foreground);
    if layout == AskUserLayout::Stacked {
        return column
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(weighted_text(option.title.clone(), selected))
            .children(option.description.clone().map(|description| {
                div()
                    .zx_text(TextRole::Caption, zx)
                    .text_color(muted)
                    .child(description)
            }));
    }
    let title_end = option.title.len();
    let text: SharedString = match &option.description {
        Some(description) => format!("{} {description}", option.title).into(),
        None => option.title.clone(),
    };
    let paragraph = |weight: FontWeight| {
        let mut highlights = vec![(
            0..title_end,
            HighlightStyle {
                font_weight: Some(weight),
                ..Default::default()
            },
        )];
        if text.len() > title_end {
            highlights.push((
                title_end..text.len(),
                HighlightStyle {
                    color: Some(muted),
                    ..Default::default()
                },
            ));
        }
        StyledText::new(text.clone()).with_highlights(highlights)
    };
    let weight = if selected {
        Weight::Semibold
    } else {
        Weight::Normal
    };
    column
        .relative()
        .child(
            div()
                .invisible()
                .child(paragraph(Weight::Semibold.font_weight())),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .child(paragraph(weight.font_weight())),
        )
}

#[allow(clippy::too_many_arguments)]
fn rows(
    ctx: &Rc<Ctx>,
    index: usize,
    answer: &AskUserAnswer,
    field: Option<&Entity<InputBaseState<TextareaMode>>>,
    zx: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let question = &ctx.questions[index];
    let qid = ctx.question_id(index);
    let multi = question.multi_select;
    let left = question.chip == AskUserChipPosition::Left;
    let stacked = question.layout == AskUserLayout::Stacked;
    let compact = zx == ZxSize::Compact;
    let (min_h, pad_y) = match (stacked, compact) {
        (false, false) => (40., 6.),
        (false, true) => (32., 4.),
        (true, false) => (56., 8.),
        (true, true) => (48., 6.),
    };
    let (pad_left, pad_right, gap) = match (left, multi) {
        (false, _) => (12., 6., 12.),
        (true, false) => (6., 6., 8.),
        (true, true) => (6., 12., 8.),
    };
    let radius = px(cx.zx().radii().item);
    let active_fill = color(cx.zx().colors().active);
    let (surface, border) = (
        color(cx.zx().colors().surface(3)),
        color(cx.zx().colors().border),
    );
    let slot_side = if compact { 24. } else { 28. };
    let count = question.options.len();

    let group = Group::new(SharedString::from(format!("zx-ask-rows-{qid}")), window, cx);
    let (handles, bounds, hovered) = {
        let state = ctx.state.read(cx);
        (state.rows.clone(), state.bounds.clone(), state.hovered)
    };
    // 键盘高亮跟着焦点;焦点离开行组时清掉。
    let keyboard = window.last_input_was_keyboard();
    let focused = handles.iter().position(|row| row.is_focused(window));
    let field_focused = field.is_some_and(|field| field.focus_handle(cx).is_focused(window));
    let lit = keyboard
        .then(|| focused.or(field_focused.then_some(count)))
        .flatten();
    if ctx.state.read(cx).lit != lit {
        ctx.state.update(cx, |state, _| state.lit = lit);
        group.set_active(lit, cx);
    }
    let lit_row = lit.or(hovered);

    let hover = |row: usize| {
        let state = ctx.state.clone();
        move |over: &bool, _: &mut Window, cx: &mut App| {
            state.update(cx, |state, cx| {
                let next = if *over {
                    Some(row)
                } else {
                    state.hovered.filter(|&other| other != row)
                };
                if state.hovered != next {
                    state.hovered = next;
                    cx.notify();
                }
            })
        }
    };

    let mut items = Vec::with_capacity(count + 1);
    for (i, option) in question.options.iter().enumerate() {
        let selected = answer.selected_ids.contains(&question.option_id(i));
        let show_arrow = !multi && lit_row == Some(i);
        let shown = ease(
            SharedString::from(format!("zx-ask-arrow-{qid}-{i}")),
            if show_arrow { 1.0_f32 } else { 0.0 },
            Tier::Fast,
            window,
            cx,
        );
        let chip = Chip {
            number: i + 1,
            selected,
            multi,
        };
        let chip_opacity = if left { 1.0 } else { 1.0 - shown };
        let slot = chip_slot(&chip, chip_opacity, zx, cx)
            .when(!left && shown > 0.0, |slot| {
                slot.child(arrow(shown, cx).debug_selector(move || format!("zx-ask-arrow-{i}")))
            })
            .when(stacked, |slot| slot.mt(px(-1.)));
        let end = (left && !multi).then(|| {
            div()
                .relative()
                .flex_none()
                .size(px(slot_side))
                .when(shown > 0.0, |end| {
                    end.child(arrow(shown, cx).debug_selector(move || format!("zx-ask-arrow-{i}")))
                })
        });
        let text = row_text(option, selected, question.layout, zx, cx);
        let name: SharedString = match &option.description {
            Some(description) => format!("{} {description}", option.title).into(),
            None => option.title.clone(),
        };
        let click = ctx.clone();
        let key = ctx.clone();
        let row = div()
            .id(SharedString::from(format!("zx-ask-row-{qid}-{i}")))
            .test_support()
            .debug_selector(move || format!("zx-ask-row-{i}"))
            .track_focus(&handles[i])
            .role(if multi {
                Role::CheckBox
            } else {
                Role::RadioButton
            })
            .aria_toggled(if selected {
                Toggled::True
            } else {
                Toggled::False
            })
            .aria_label(name)
            .relative()
            .flex()
            .w_full()
            .min_h(px(min_h))
            .py(px(pad_y))
            .pl(px(pad_left))
            .pr(px(pad_right))
            .gap(px(gap))
            .rounded(radius)
            .cursor_pointer()
            .map(|row| {
                if stacked {
                    row.items_start()
                } else {
                    row.items_center()
                }
            })
            .on_hover(hover(i))
            .on_click(move |_, window, cx| click.select(i, window, cx))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let stroke = event.keystroke.key.as_str();
                if (stroke == "enter" || stroke == "space") && !event.keystroke.modifiers.modified()
                {
                    window.prevent_default();
                    cx.stop_propagation();
                    key.select(i, window, cx);
                }
            })
            .child(measure(bounds[i].clone()));
        let row = if left {
            row.child(slot).child(text).children(end)
        } else {
            row.child(text).child(slot)
        };
        items.push(group.item(i, row).selected(selected).into_any_element());
    }

    if let Some(field) = field {
        let filled = answer.filled();
        let empty_focus = field_focused && !filled;
        let has_arrow = !multi
            && filled
            && (field_focused || hovered == Some(count));
        let shown = ease(
            SharedString::from(format!("zx-ask-arrow-{qid}-other")),
            if has_arrow { 1.0_f32 } else { 0.0 },
            Tier::Fast,
            window,
            cx,
        );
        // 文字超过一行时改为顶对齐。
        let height = window.use_keyed_state(
            SharedString::from(format!("zx-ask-height-{qid}")),
            cx,
            |_, _| Rc::new(Cell::new(Bounds::<Pixels>::default())),
        );
        let height = height.read(cx).clone();
        let line = TextRole::Body.metrics(zx).line_height;
        let tall = f32::from(height.get().size.height) > line * 1.5;
        let chip = Chip {
            number: count + 1,
            selected: filled,
            multi,
        };
        let submit = ctx.clone();
        let button = (shown > 0.0).then(|| {
            div()
                .id("zx-ask-other-submit")
                .test_support()
                .debug_selector(|| "zx-ask-other-submit".into())
                .role(Role::Button)
                .aria_label("Submit answer")
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    submit.submit(window, cx);
                })
                .absolute()
                .inset_0()
                .child(arrow(shown, cx))
        });
        let chip_opacity = if left { 1.0 } else { 1.0 - shown };
        let mut slot = chip_slot(&chip, chip_opacity, zx, cx).when(tall, |slot| slot.mt(px(-5.)));
        let mut end = None;
        if left {
            end = (!multi).then(|| {
                div()
                    .relative()
                    .flex_none()
                    .size(px(slot_side))
                    .children(button)
            });
        } else {
            slot = slot.children(button);
        }
        let target = field.downgrade();
        let input = div()
            .relative()
            .flex_1()
            .min_w_0()
            .child(measure(height))
            .child(editor(ctx, question, field, zx, window, cx));
        let row = div()
            .id(SharedString::from(format!("zx-ask-other-{qid}")))
            .test_support()
            .debug_selector(|| "zx-ask-other".into())
            .flex()
            .w_full()
            .min_h(px(min_h))
            .py(px(pad_y - 1.))
            .pl(px(pad_left - 1.))
            .pr(px(pad_right - 1.))
            .gap(px(gap))
            .rounded(radius)
            .border_1()
            .border_color(border.opacity(0.))
            .cursor_text()
            .map(|row| {
                if tall {
                    row.items_start()
                } else {
                    row.items_center()
                }
            })
            .when(empty_focus, |row| row.bg(surface).border_color(border))
            .on_hover(hover(count))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let _ = target.update(cx, |field, cx| field.focus(window, cx));
                window.prevent_default();
            });
        let row = if left {
            row.child(slot).child(input).children(end)
        } else {
            row.child(input).child(slot)
        };
        items.push(group.item(count, row).selected(filled).into_any_element());
    }

    let ring = focused
        .filter(|_| keyboard)
        .map(|row| (row, bounds[row].clone()));
    let total = count + usize::from(field.is_some());
    let keys = ctx.clone();
    let gap_click = ctx.clone();
    let container = group
        .container()
        .highlight(Highlight::new().radius(radius))
        .merge(Merge::new().color(active_fill).radius(radius).instant())
        .on_gap_click(move |row, window, cx| {
            if row < count {
                gap_click.select(row, window, cx);
            } else {
                gap_click.focus_row(row, window, cx);
            }
        })
        .relative()
        .flex()
        .flex_col()
        .gap(px(2.))
        .children(items)
        .child(focus_ring_layer(
            SharedString::from(format!("zx-ask-ring-{qid}")).into(),
            ring,
            window,
            cx,
        ));

    div()
        .id("zx-ask-rows")
        .test_support()
        .role(if multi {
            Role::Group
        } else {
            Role::RadioGroup
        })
        .aria_label(question.title.clone())
        .mx(px(-12.))
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            let Some(current) = keys
                .state
                .read(cx)
                .rows
                .iter()
                .position(|row| row.is_focused(window))
            else {
                return;
            };
            match event.keystroke.key.as_str() {
                "down" => keys.focus_row((current + 1) % total, window, cx),
                "up" => keys.focus_row((current + total - 1) % total, window, cx),
                "home" => keys.focus_row(0, window, cx),
                "end" => keys.focus_row(total - 1, window, cx),
                "left" => keys.back(window, cx),
                "right" => keys.skip(window, cx),
                _ => return,
            }
            window.prevent_default();
            cx.stop_propagation();
        })
        .child(container)
        .into_any_element()
}
