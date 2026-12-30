//! 一次问一题的问卷卡片:单选、多选、自定义回答与自由输入。
//! 手感记录见 `components/ask-user-questions/craft.md`。
//!
//! 行组与复选组用同一套 `Highlight`、合并选中底和焦点环。每一题单独建一块视图,
//! 换题整块重建,高度由外层的 layout animation 过渡。

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::Checked;
use nsh_core::element::{
    Input as Editor, KeyOptions, Owner, apple_keys, input as editor, layout_rtl, on_key_with,
    request_animation_frame,
};
use nsh_core::keymap::{Keystroke, OverFocused, When};
use nsh_core::platform::InputModality;
use nsh_core::prelude::*;

use crate::button::{ButtonSize, ButtonVariant, button};
use crate::carousel_dots::JsFn;
use crate::checkbox_group::weighted_label;
use crate::glyphs::{Glyph, glyph_with};
use crate::input::{TextValue, editor_text};
use crate::kbd::shortcut_mac;
use crate::primitives::{
    Group, Highlight, LayoutItem, Roving, Tier, color_transition, fade, group, highlight, layout,
    leave, merge, roving, travel,
};
use crate::theme::{Size, color, palette, radii, radius, reduced_motion, scope_size};
use crate::tokens::FontWeight as Weight;
use crate::typography::{MONO, TextRole, type_role, typed};

#[cfg(test)]
mod tests;

/// 卡片最大宽度。
const MAX_WIDTH: f32 = 520.0;
/// 视口不小于它时用宽版内边距,并显示页脚图标与键帽。
const WIDE: f32 = 640.0;
/// 行组的左右负外边距:悬停底比文字宽。
const ROW_BLEED: f32 = 12.0;
const ROW_GAP: f32 = 2.0;
/// 行尾单独的箭头格(序号在左时),两档相同。
const END: f32 = 28.0;
/// 多行自由输入框的最小高度。
const FREE_MULTILINE: f32 = 76.0;

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum AskUserLayout {
    /// 描述跟在标题后面。
    #[default]
    Inline,
    /// 描述在标题下方。
    Stacked,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum AskUserChipPosition {
    #[default]
    Right,
    Left,
}

/// One choice of a question.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AskUserOption {
    /// Value stored in the answer; position when omitted.
    pub id: Option<SharedString>,
    /// Main label.
    pub title: SharedString,
    /// Muted explanation.
    pub description: Option<SharedString>,
}

/// One question of [`AskUserQuestions`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AskUserQuestion {
    /// Key of the answer; position when omitted.
    pub id: Option<SharedString>,
    /// The question.
    pub title: SharedString,
    /// Choices, ideally two to five. Not used with free text.
    #[prop(default)]
    pub options: Vec<AskUserOption>,
    /// Allow several choices and show a continue button.
    #[prop(default)]
    pub multi_select: bool,
    /// Add a write-in row after the options.
    #[prop(default)]
    pub allow_other: bool,
    /// Placeholder of the write-in row.
    pub other_placeholder: Option<SharedString>,
    /// Offer the skip button; true when omitted.
    pub skippable: Option<bool>,
    /// Text of the continue button; defaults to Continue, or Finish on the last question.
    pub next_label: Option<SharedString>,
    /// Description beside the title or under it.
    #[prop(default)]
    pub layout: AskUserLayout,
    /// Side of the number chip.
    #[prop(default)]
    pub chip_position: AskUserChipPosition,
    /// Answer with a text field only.
    #[prop(default)]
    pub free_text: bool,
    /// Placeholder of the free text field.
    pub free_text_placeholder: Option<SharedString>,
    /// Start tall (the default); when false, one row where Enter submits.
    pub free_text_multiline: Option<bool>,
    /// Checked on submit; a returned message blocks and is shown.
    #[prop(default, ts = "(value: string) => string | null")]
    pub free_text_validate: JsFn<String, Option<SharedString>>,
}

impl AskUserQuestion {
    fn text_mode(&self) -> bool {
        self.free_text
    }

    fn multi(&self) -> bool {
        self.multi_select && !self.free_text
    }

    fn other(&self) -> bool {
        self.allow_other && !self.free_text
    }

    fn can_skip(&self) -> bool {
        self.skippable != Some(false)
    }

    fn single_line(&self) -> bool {
        self.free_text_multiline == Some(false)
    }

    fn option_id(&self, index: usize) -> String {
        self.options[index]
            .id
            .as_ref()
            .map_or_else(|| format!("o-{index}"), ToString::to_string)
    }

    fn id(&self, index: usize) -> String {
        self.id
            .as_ref()
            .map_or_else(|| format!("q-{index}"), ToString::to_string)
    }
}

/// The answer of one question.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AskUserAnswer {
    /// Question this answers.
    pub question_id: SharedString,
    /// Chosen option ids.
    pub selected_ids: Vec<SharedString>,
    /// Write-in or free text.
    pub other_text: Option<SharedString>,
    /// True if the question was skipped.
    pub skipped: bool,
}

impl AskUserAnswer {
    /// 自定义回答或自由输入里有非空白文字。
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
            .map(|text| SharedString::from(text.to_owned()))
    }

    fn has(&self, id: &str) -> bool {
        self.selected_ids.iter().any(|other| &**other == id)
    }
}

/// 问题 id → 回答。
pub type AskUserAnswers = BTreeMap<String, AskUserAnswer>;

fn answer_of(answers: &AskUserAnswers, id: &str) -> AskUserAnswer {
    answers.get(id).cloned().unwrap_or_else(|| AskUserAnswer {
        question_id: id.to_owned().into(),
        ..AskUserAnswer::default()
    })
}

/// The props of [`AskUserQuestions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AskUserQuestionsProps {
    /// Questions in order.
    pub questions: Prop<Vec<AskUserQuestion>>,
    /// Controlled index of the shown question.
    pub current_index: Prop<Option<i32>>,
    /// Initial index when uncontrolled.
    #[prop(default)]
    pub default_current_index: Prop<i32>,
    /// Controlled answers keyed by question id.
    pub answers: Prop<Option<AskUserAnswers>>,
    /// Initial answers when uncontrolled.
    #[prop(default)]
    pub default_answers: Prop<AskUserAnswers>,
    /// Text of the skip button.
    #[prop(default = SharedString::from("Skip"))]
    pub skip_label: Prop<SharedString>,
    /// Size step for the whole card. Without it, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
}

/// The events of [`AskUserQuestions`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AskUserQuestionsEvent {
    /// The shown question changes.
    #[args(index)]
    CurrentIndexChange(u32),
    /// Any answer changes.
    #[args(answers)]
    AnswersChange(AskUserAnswers),
    /// The last question was answered or skipped.
    #[args(answers)]
    Complete(AskUserAnswers),
    /// A question was skipped.
    #[args(question_id, index)]
    Skip(SharedString, u32),
}

type Shown = Option<(usize, AskUserQuestion)>;

/// 卡片内各处共用的状态与操作。
#[derive(Clone, Copy)]
struct Ctx {
    questions: Memo<Rc<Vec<AskUserQuestion>>>,
    /// 画出来的题号与题目。
    shown: Memo<Shown>,
    controlled_index: Prop<Option<i32>>,
    own_index: Signal<usize>,
    controlled_answers: Prop<Option<AskUserAnswers>>,
    own_answers: Signal<AskUserAnswers>,
    answers: Memo<AskUserAnswers>,
    /// 写入以这里的最新值为准:受控时父级回传之前可能已经又点了一次。
    latest: Stored<AskUserAnswers>,
    error: Signal<Option<SharedString>>,
    /// 换题后把焦点放到第一行。
    restore: Stored<bool>,
    /// 当前题行组的焦点状态。
    rows: Stored<Option<Roving>>,
    /// 当前题的文本框。
    field: Stored<Option<ElementRef>>,
    region: ElementRef,
    wide: Memo<bool>,
    events: Scope<AskUserQuestionsEvent>,
}

impl Ctx {
    fn current(self) -> Option<(usize, AskUserQuestion, AskUserAnswer)> {
        let (index, question) = self.shown.get_untracked()?;
        let id = question.id(index);
        let answer = self.latest.with(|all| answer_of(all, &id));
        Some((index, question, answer))
    }

    fn write(self, answer: AskUserAnswer) {
        let next = self.latest.with(|all| {
            all.insert(answer.question_id.to_string(), answer);
            all.clone()
        });
        if self.controlled_answers.get_untracked().is_none() {
            self.own_answers.set(next.clone());
        }
        self.events.emit(AskUserQuestionsEvent::AnswersChange(next));
    }

    fn go(self, next: usize) {
        // 只有焦点环正显示着(键盘操作)才把焦点带到新题。
        let keyboard = untracked(input_modality) == Some(InputModality::Keyboard);
        let focused = self
            .rows
            .with(|rows| rows.clone())
            .is_some_and(|rows| untracked(|| rows.focused()).is_some());
        self.restore.with(|restore| *restore = keyboard && focused);
        self.error.set(None);
        if self.controlled_index.get_untracked().is_none() {
            self.own_index.set(next);
        }
        self.events
            .emit(AskUserQuestionsEvent::CurrentIndexChange(next as u32));
    }

    fn advance(self, from: usize) {
        if from + 1 < self.questions.with_untracked(|all| all.len()) {
            self.go(from + 1);
        } else {
            let answers = self.latest.with(|all| all.clone());
            self.events.emit(AskUserQuestionsEvent::Complete(answers));
        }
    }

    fn select(self, option: usize) {
        let Some((index, question, mut answer)) = self.current() else {
            return;
        };
        if question.text_mode() || option >= question.options.len() {
            return;
        }
        let id = question.option_id(option);
        answer.skipped = false;
        if question.multi() {
            match answer.selected_ids.iter().position(|other| **other == *id) {
                Some(at) => {
                    answer.selected_ids.remove(at);
                }
                None => answer.selected_ids.push(id.into()),
            }
            self.write(answer);
            return;
        }
        if !answer.filled() {
            answer.other_text = None;
        }
        answer.selected_ids = vec![id.into()];
        self.write(answer);
        self.advance(index);
    }

    fn submit(self) {
        let Some((index, question, mut answer)) = self.current() else {
            return;
        };
        let text = answer.trimmed();
        answer.skipped = false;
        if question.multi() {
            if answer.selected_ids.is_empty() && text.is_none() {
                return;
            }
            answer.other_text = text;
            self.write(answer);
            self.advance(index);
            return;
        }
        let Some(value) = text else {
            return;
        };
        answer.selected_ids.clear();
        answer.other_text = Some(value.clone());
        let accept = move |answer: AskUserAnswer| {
            self.write(answer);
            self.advance(index);
        };
        if !question.text_mode() || question.free_text_validate == JsFn::default() {
            accept(answer);
            return;
        }
        // TSX 的校验函数在下一个任务里返回:期间换了题或改了字就作废。
        let typed = self.latest.with(|all| answer_of(all, &answer.question_id));
        question
            .free_text_validate
            .request(value.to_string(), move |error| {
                let stale = self.shown.get_untracked().is_none_or(|(now, _)| now != index)
                    || self
                        .latest
                        .with(|all| answer_of(all, &answer.question_id))
                        != typed;
                if stale {
                    return;
                }
                match error {
                    Some(error) => self.error.set(Some(error)),
                    None => accept(answer),
                }
            });
    }

    fn skip(self) {
        let Some((index, question, mut answer)) = self.current() else {
            return;
        };
        if self.questions.with_untracked(|all| all.len()) < 2 || !question.can_skip() {
            return;
        }
        answer.skipped = true;
        let id = answer.question_id.clone();
        self.write(answer);
        self.events
            .emit(AskUserQuestionsEvent::Skip(id, index as u32));
        self.advance(index);
    }

    fn back(self) {
        if let Some((index, _)) = self.shown.get_untracked()
            && index > 0
        {
            self.go(index - 1);
        }
    }

    fn type_text(self, value: &str) {
        let Some((_, question, mut answer)) = self.current() else {
            return;
        };
        if answer.other_text.as_deref().unwrap_or_default() == value {
            return;
        }
        // 文本换行时问题区高度跟着走
        self.animate_height();
        if !question.multi() && !question.text_mode() && !value.trim().is_empty() {
            answer.selected_ids.clear();
        }
        answer.other_text = Some(value.to_owned().into());
        answer.skipped = false;
        if question.text_mode() {
            self.error.set(None);
        }
        self.write(answer);
    }

    fn animate_height(self) {
        if !reduced_motion() {
            self.region.animate_layout(Tier::Slow.layout());
        }
    }

    /// 数字键:选第 `number` 项,最后一个编号之后是自定义行。
    fn digit(self, number: usize) {
        let Some((_, question, _)) = self.current() else {
            return;
        };
        if question.text_mode() {
            return;
        }
        if number < question.options.len() {
            self.select(number);
        } else if number == question.options.len()
            && question.other()
            && let Some(field) = self.field.with(|field| *field)
        {
            field.focus();
        }
    }
}

/// 一张挂着的卡片,数字键在它们之间挑一张响应。
struct Instance {
    /// 焦点在卡内。
    within: Cell<bool>,
    press: Box<dyn Fn(usize)>,
}

thread_local! {
    /// 挂载顺序。
    static INSTANCES: RefCell<Vec<Rc<Instance>>> = const { RefCell::new(Vec::new()) };
}

/// 含焦点的卡片,否则最后挂载的。
fn respond(number: usize) {
    let target = INSTANCES.with_borrow(|all| {
        all.iter()
            .rev()
            .find(|instance| instance.within.get())
            .or(all.last())
            .cloned()
    });
    if let Some(target) = target {
        (target.press)(number);
    }
}

/// 数字 1–9 整个窗口生效,输入框里打字不触发。返回的函数在卡片首次布局时登记它:
/// 同一批挂载的组件体是倒着执行的,布局事件才按页面顺序到。
fn listen_digits(ctx: Ctx, card: ElementRef, within: Signal<bool>) -> impl Fn() + 'static {
    let owner = Owner::current();
    let instance = Rc::new(Instance {
        within: Cell::new(false),
        press: Box::new(move |number| owner.run(|| ctx.digit(number))),
    });
    let (entered, left) = (instance.clone(), instance.clone());
    card.on_focus_in(move || {
        entered.within.set(true);
        within.set(true);
    });
    card.on_focus_out(move || {
        left.within.set(false);
        within.set(false);
    });
    let registered = instance.clone();
    cleanup(move || {
        INSTANCES.with_borrow_mut(|all| all.retain(|other| !Rc::ptr_eq(other, &registered)));
    });
    for number in 0..9 {
        on_key_with(
            &(number + 1).to_string(),
            KeyOptions {
                when: When::NotEditing,
                ..KeyOptions::default()
            },
            move |_| respond(number),
        );
    }
    let registered = Cell::new(false);
    move || {
        if !registered.replace(true) {
            INSTANCES.with_borrow_mut(|all| all.push(instance.clone()));
        }
    }
}

/// 两档尺寸与宽窄视口下的数值。
#[derive(Clone, Copy)]
struct Metrics {
    inline: f32,
    counter_top: f32,
    counter_bottom: f32,
    end: f32,
    footer_bottom: f32,
    row: f32,
    row_pad: f32,
    stacked: f32,
    stacked_pad: f32,
    chip: f32,
    chip_inner: f32,
    bleed: f32,
    free_pad: f32,
    free_single: f32,
    arrow: f32,
}

fn metrics(size: Size, wide: bool) -> Metrics {
    let by = |default: f32, compact: f32| match size {
        Size::Default => default,
        Size::Compact => compact,
    };
    let wider = |wide_value: f32, narrow: f32| if wide { wide_value } else { narrow };
    Metrics {
        inline: by(wider(20.0, 16.0), wider(16.0, 14.0)),
        counter_top: by(wider(16.0, 14.0), wider(12.0, 10.0)),
        counter_bottom: by(8.0, 6.0),
        end: by(wider(12.0, 10.0), wider(10.0, 8.0)),
        footer_bottom: by(8.0, 6.0),
        row: by(40.0, 32.0),
        row_pad: by(6.0, 4.0),
        stacked: by(56.0, 48.0),
        stacked_pad: by(8.0, 6.0),
        chip: by(28.0, 24.0),
        chip_inner: by(20.0, 18.0),
        bleed: by(12.0, 10.0),
        free_pad: by(10.0, 8.0),
        free_single: by(40.0, 32.0),
        arrow: by(14.0, 12.0),
    }
}

/// A card that walks someone through a few questions, one at a time.
#[component]
pub fn AskUserQuestions(
    props: AskUserQuestionsProps,
    cx: Scope<AskUserQuestionsEvent>,
) -> impl IntoElement {
    let size = scope_size(move || props.size.get());
    let questions = computed(move || Rc::new(props.questions.get()));
    let own_index = signal(props.default_current_index.get_untracked().max(0) as usize);
    let index = computed(move || {
        let index = props
            .current_index
            .get()
            .map_or_else(|| own_index.get(), |index| index.max(0) as usize);
        index.min(questions.with(|all| all.len()).saturating_sub(1))
    });
    let shown = computed(move || {
        let index = index.get();
        questions.with(|all| all.get(index).map(|question| (index, question.clone())))
    });
    let own_answers = signal(props.default_answers.get_untracked());
    let answers = computed(move || props.answers.get().unwrap_or_else(|| own_answers.get()));
    let latest = stored(answers.get_untracked());
    effect(move || {
        let next = answers.get();
        latest.with(|all| *all = next);
    });
    let card = element_ref();
    let ctx = Ctx {
        questions,
        shown,
        controlled_index: props.current_index,
        own_index,
        controlled_answers: props.answers,
        own_answers,
        answers,
        latest,
        error: signal(None),
        restore: stored(false),
        rows: stored(None),
        field: stored(None),
        region: element_ref(),
        wide: computed(|| window().width.0 >= WIDE),
        events: cx,
    };
    let within = signal(false);
    let register = listen_digits(ctx, card, within);
    submit_shortcut(ctx, within);

    // 换题:高度过渡,错误清掉
    let key = computed(move || {
        shown.with(|shown| {
            shown
                .as_ref()
                .map(|(index, question)| (*index, question.id(*index)))
        })
    });
    let first = Cell::new(true);
    effect(move || {
        key.with(|_| {});
        if !first.replace(false) {
            untracked(|| {
                ctx.animate_height();
                ctx.error.set(None);
            });
        }
    });

    let empty = computed(move || questions.with(|all| all.is_empty()));
    let skip_label = props.skip_label;
    typed(view(), TextRole::Body, Weight::NORMAL)
        .element_ref(&card)
        .on_layout(move |_: &Bounds<Points>| register())
        .w(relative(1.0))
        .max_w(px(MAX_WIDTH))
        .flex_col()
        .overflow_hidden()
        .border_1()
        .border_color(color(|p| p.border))
        .rounded(radius(|r| r.container))
        .bg(move || -> AdaptiveColor { rgba(palette().surface(3)).into() })
        .text_color(color(|p| p.foreground))
        .child(dynamic(move || {
            if empty.get() {
                text("No questions.")
                    .p(px(20.0))
                    .text_color(color(|p| p.muted_foreground))
                    .into_element()
            } else {
                untracked(|| content(ctx, size, skip_label)).into_element()
            }
        }))
}

/// ⌘/Ctrl+Enter 在卡内任意处提交,聚焦的按钮和行不再响应。
fn submit_shortcut(ctx: Ctx, within: Signal<bool>) {
    let submits = computed(move || {
        ctx.shown.with(|shown| {
            shown
                .as_ref()
                .is_some_and(|(_, question)| question.multi() || question.text_mode())
        })
    });
    effect(move || {
        if !(within.get() && submits.get()) {
            return;
        }
        on_key_with(
            if apple_keys() {
                "cmd+enter"
            } else {
                "ctrl+enter"
            },
            KeyOptions {
                when: When::Always,
                over_focused: OverFocused::Always,
                ..KeyOptions::default()
            },
            move |_| ctx.submit(),
        );
    });
}

/// 题号行、问题区和页脚。
fn content(
    ctx: Ctx,
    size: impl Fn() -> Size + Copy + 'static,
    skip_label: Prop<SharedString>,
) -> View {
    let of = move || metrics(size(), ctx.wide.get());
    let shown = ctx.shown;
    let counter = typed(
        text(move || {
            let index = shown.with(|shown| shown.as_ref().map_or(0, |(index, _)| *index));
            let count = ctx.questions.with(|all| all.len());
            SharedString::from(format!("Question {} of {count}", index + 1))
        }),
        TextRole::Caption,
        Weight::NORMAL,
    )
    .pt(move || -> Length { px(of().counter_top).into() })
    .pb(move || -> Length { px(of().counter_bottom).into() })
    .px(move || -> Length { px(of().inline).into() })
    .text_color(color(|p| p.muted_foreground));

    let back = computed(move || shown.with(|s| s.as_ref().is_some_and(|(i, _)| *i > 0)));
    let skip = computed(move || {
        ctx.questions.with(|all| all.len()) > 1
            && shown.with(|s| s.as_ref().is_some_and(|(_, q)| q.can_skip()))
    });
    let submit = computed(move || {
        shown.with(|s| s.as_ref().is_some_and(|(_, q)| q.multi() || q.text_mode()))
    });
    let has_footer = computed(move || back.get() || skip.get() || submit.get());

    let block = view()
        .element_ref(&ctx.region)
        .flex_shrink_0()
        .overflow_hidden()
        .child(dynamic(move || {
            let shown = shown.get();
            untracked(|| match shown {
                Some((index, question)) => {
                    question_block(ctx, size, index, question, has_footer).into_element()
                }
                None => view().into_element(),
            })
        }));

    view()
        .child(counter)
        .child(block)
        .child(footer(ctx, size, skip_label, back, skip, submit))
}

/// 一题:标题,加行组或自由输入框。
fn question_block(
    ctx: Ctx,
    size: impl Fn() -> Size + Copy + 'static,
    index: usize,
    question: AskUserQuestion,
    has_footer: Memo<bool>,
) -> View {
    let of = move || metrics(size(), ctx.wide.get());
    ctx.rows.with(|rows| *rows = None);
    ctx.field.with(|field| *field = None);
    let title = question.title.clone();
    let heading = typed(text(title.clone()), TextRole::Title, Weight::SEMIBOLD)
        .role(AccessibilityRole::Header);
    let id = question.id(index);
    let answer = computed(move || ctx.answers.with(|all| answer_of(all, &id)));
    let body = if question.text_mode() {
        ctx.restore.with(|restore| *restore = false);
        free_field(ctx, size, &question, answer)
    } else {
        option_rows(ctx, size, Rc::new(question), title, answer)
    };
    view()
        .flex_col()
        .gap(px(8.0))
        .px(move || -> Length { px(of().inline).into() })
        .pb(move || -> Length { px(if has_footer.get() { 4.0 } else { of().end }).into() })
        .child(heading)
        .child(body)
}

/// 行组里一行要用到的东西。
#[derive(Clone)]
struct Rows {
    ctx: Ctx,
    question: Rc<AskUserQuestion>,
    answer: Memo<AskUserAnswer>,
    items: Group,
    roving: Roving,
    highlight: Highlight,
    /// 焦点所在的选项行。Tab 停靠点跟着它走:不能停靠的视图也不能用脚本聚焦。
    cursor: Signal<Option<usize>>,
}

impl Rows {
    /// 选项行加自定义行。
    fn total(&self) -> usize {
        self.question.options.len() + usize::from(self.question.other())
    }

    fn selected(&self, row: usize) -> impl Fn() -> bool + Clone + 'static {
        let (question, answer) = (self.question.clone(), self.answer);
        move || {
            answer.with(|answer| {
                if row < question.options.len() {
                    answer.has(&question.option_id(row))
                } else {
                    answer.filled()
                }
            })
        }
    }

    fn lit(&self, row: usize) -> Memo<bool> {
        let highlight = self.highlight.clone();
        computed(move || highlight.active() == Some(row))
    }

    /// 移到第 `row` 行,首尾循环。自定义行登记的是文本框,落上去就聚焦它。
    fn move_to(&self, row: isize) {
        let row = row.rem_euclid(self.total() as isize) as usize;
        if row < self.question.options.len() {
            self.cursor.set(Some(row));
        }
        self.roving.focus(row);
    }
}

fn option_rows(
    ctx: Ctx,
    size: impl Fn() -> Size + Copy + 'static,
    question: Rc<AskUserQuestion>,
    title: SharedString,
    answer: Memo<AskUserAnswer>,
) -> View {
    let items = group();
    let highlight = highlight(items.clone()).over_selected();
    let roving = roving(items.clone());
    roving.light(highlight.clone());
    ctx.rows.with(|rows| *rows = Some(roving.clone()));
    let cursor = signal(None);
    effect({
        let roving = roving.clone();
        move || {
            if roving.focused().is_none() {
                cursor.set(None);
            }
        }
    });
    let rows = Rows {
        ctx,
        question,
        answer,
        items,
        roving,
        highlight,
        cursor,
    };
    let total = rows.total();
    let other = rows.question.other().then(|| total - 1);

    let selected: Vec<_> = (0..total).map(|row| rows.selected(row)).collect();
    let merged = merge(rows.items.clone(), move || {
        selected
            .iter()
            .enumerate()
            .filter(|(_, selected)| selected())
            .map(|(row, _)| row)
            .collect()
    })
    .styled(|p| p.active, || radii().merged)
    .layer();

    // 选中行自己有底色,不再叠悬停色
    let wash = {
        let selected: Vec<_> = (0..total).map(|row| rows.selected(row)).collect();
        let highlight = rows.highlight.clone();
        view()
            .absolute()
            .inset(px(0.0))
            .pointer_events(PointerEvents::None)
            .opacity(move || {
                let covered = highlight
                    .active()
                    .and_then(|row| selected.get(row))
                    .is_some_and(|selected| selected());
                if covered { 0.0_f32 } else { 1.0 }
            })
            .child(rows.highlight.layer())
    };
    // 自定义行不画焦点环
    let ring = {
        let roving = rows.roving.clone();
        view()
            .absolute()
            .inset(px(0.0))
            .pointer_events(PointerEvents::None)
            .opacity(move || {
                if other.is_some() && roving.focused() == other {
                    0.0_f32
                } else {
                    1.0
                }
            })
            .child(rows.roving.ring_view())
    };

    let list = view()
        .flex_col()
        .gap(px(ROW_GAP))
        .mx(px(-ROW_BLEED))
        .role(if rows.question.multi() {
            AccessibilityRole::Group
        } else {
            AccessibilityRole::Radiogroup
        })
        .label(title)
        .capture_keys(KeyCapture::keys(
            ["up", "down", "left", "right", "home", "end"]
                .into_iter()
                .filter_map(|key| Keystroke::parse(key, os()).ok()),
        ));
    let pressed = rows.clone();
    let mut list = rows
        .highlight
        .attach(list, move |row| {
            if row < pressed.question.options.len() {
                pressed.ctx.select(row);
            } else {
                pressed.move_to(row as isize);
            }
        })
        .focusable(false)
        .child(wash)
        .child(merged);
    for row in 0..rows.question.options.len() {
        list = list.child(option_row(&rows, size, row));
    }
    if let Some(row) = other {
        list = list.child(other_row(&rows, size, row));
    }
    let list = list.child(ring);

    if ctx.restore.with(|restore| std::mem::take(restore)) {
        let rows = rows.clone();
        request_animation_frame(move |_| rows.move_to(0));
    }
    list
}

/// 行的公共外观:尺寸、内边距、对齐。
fn row_frame(
    rows: &Rows,
    size: impl Fn() -> Size + Copy + 'static,
    top_aligned: impl Fn() -> bool + 'static,
) -> View {
    let ctx = rows.ctx;
    let of = move || metrics(size(), ctx.wide.get());
    let left = rows.question.chip_position == AskUserChipPosition::Left;
    let multi = rows.question.multi();
    let stacked = rows.question.layout == AskUserLayout::Stacked;
    view()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .style_when(move || stacked || top_aligned(), |style| style.items_start())
        .gap(px(if left { 8.0 } else { 12.0 }))
        .min_h(move || -> Length { px(if stacked { of().stacked } else { of().row }).into() })
        .py(move || -> Length {
            px(if stacked {
                of().stacked_pad
            } else {
                of().row_pad
            })
            .into()
        })
        .ps(px(if left { 6.0 } else { 12.0 }))
        .pe(px(if left && multi { 12.0 } else { 6.0 }))
        .rounded(radius(|r| r.item))
        .cursor_pointer()
}

fn option_row(rows: &Rows, size: impl Fn() -> Size + Copy + 'static, row: usize) -> View {
    let ctx = rows.ctx;
    let question = rows.question.clone();
    let option = &question.options[row];
    let selected = rows.selected(row);
    let item = rows.items.item(row, || false, selected.clone());
    let node = item.node();
    rows.roving.register(row, node);
    let lit = rows.lit(row);

    let multi = question.multi();
    let left = question.chip_position == AskUserChipPosition::Left;
    let stacked = question.layout == AskUserLayout::Stacked;
    let arrow_shown = move || !multi && lit.get();
    let lift = move || if stacked { -1.0 } else { 0.0 };
    // 序号在左时箭头单独占行尾一格,不盖住序号
    let chip = {
        let selected = selected.clone();
        move |covered: bool| {
            chip_slot(
                rows,
                size,
                row,
                selected.clone(),
                move || covered && arrow_shown(),
                lift,
            )
        }
    };
    let arrow = move || arrow_layer(size, arrow_shown, None);

    let title = option.title.clone();
    let label = weighted_label(Prop::from(title.clone()), selected.clone());
    let description = option.description.clone().filter(|text| !text.is_empty());
    let name = match &description {
        Some(description) => SharedString::from(format!("{title} {description}")),
        None => title,
    };
    let body = view().flex_1().min_w(px(0.0));
    let body = match description {
        Some(description) if stacked => body.items_start().gap(px(2.0)).child(label).child(
            typed(text(description), TextRole::Caption, Weight::NORMAL)
                .text_color(color(|p| p.muted_foreground)),
        ),
        Some(description) => body.child(
            typed(text(""), TextRole::Body, Weight::NORMAL)
                .child(label)
                .child(" ")
                .child(text(description).text_color(color(|p| p.muted_foreground))),
        ),
        None => body.items_start().child(label),
    };

    let (keys, pressed) = (rows.clone(), rows.clone());
    let (focusing, blurring) = (rows.roving.clone(), rows.roving.clone());
    let owner = Owner::current();
    // 整组一个停靠点:焦点所在行,否则第一个已选行,否则第一行
    let cursor = rows.cursor;
    let tab_stop = {
        let (question, answer) = (rows.question.clone(), rows.answer);
        computed(move || {
            cursor.get().unwrap_or_else(|| {
                answer.with(|answer| {
                    (0..question.options.len())
                        .find(|&i| answer.has(&question.option_id(i)))
                        .unwrap_or(0)
                })
            })
        })
    };
    let mut view = row_frame(rows, size, || false)
        .role(if multi {
            AccessibilityRole::Checkbox
        } else {
            AccessibilityRole::Radio
        })
        .label(name)
        .accessibility_state(move || AccessibilityState {
            checked: Some(if selected() {
                Checked::True
            } else {
                Checked::False
            }),
            ..AccessibilityState::default()
        })
        .focusable(move || tab_stop.get() == row)
        .on_press(move |_: &PressEvent| pressed.ctx.select(row))
        // 指针按下也把焦点放到行上,方向键才接得上
        .on_press_down(move |_: &PressEvent| {
            cursor.set(Some(row));
            node.focus();
        })
        .on_focus(move |_: &()| {
            cursor.set(Some(row));
            focusing.has_focus(row);
        })
        .on_blur(move |_: &()| blurring.lost_focus(row, &owner))
        .on_key_down(move |event: &KeyEvent| {
            let modifiers = event.modifiers;
            if modifiers.alt || modifiers.ctrl || modifiers.cmd {
                return;
            }
            match &*event.key {
                "ArrowDown" => keys.move_to(row as isize + 1),
                "ArrowUp" => keys.move_to(row as isize - 1),
                "Home" => keys.move_to(0),
                "End" => keys.move_to(-1),
                key @ ("ArrowLeft" | "ArrowRight") => {
                    if (key == "ArrowRight") != untracked(layout_rtl) {
                        ctx.skip();
                    } else {
                        ctx.back();
                    }
                }
                _ => {}
            }
        })
        .child(left.then(|| chip(false)))
        .child(body);
    view = if !left {
        let chip = chip(true);
        view.child(if multi { chip } else { chip.child(arrow()) })
    } else if !multi {
        view.child(end_slot(|| END, lift).child(arrow()))
    } else {
        view
    };
    item.attach(view)
}

/// 固定尺寸、内容居中的一格。
fn end_slot(
    side: impl Fn() -> f32 + Copy + 'static,
    lift: impl Fn() -> f32 + 'static,
) -> View {
    view()
        .relative()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .w(move || -> Length { px(side()).into() })
        .h(move || -> Length { px(side()).into() })
        .top(move || -> Length { px(lift()).into() })
}

/// 序号位:数字(单选)或方框(多选);`covered` 时数字让给提交箭头。
fn chip_slot(
    rows: &Rows,
    size: impl Fn() -> Size + Copy + 'static,
    row: usize,
    selected: impl Fn() -> bool + Clone + 'static,
    covered: impl Fn() -> bool + 'static,
    lift: impl Fn() -> f32 + 'static,
) -> View {
    let ctx = rows.ctx;
    let multi = rows.question.multi();
    let of = move || metrics(size(), ctx.wide.get());
    let weight = {
        let selected = selected.clone();
        move || {
            if selected() {
                Weight::SEMIBOLD
            } else {
                Weight::NORMAL
            }
        }
    };
    let ink = selected.clone();
    let number = typed(
        text((row + 1).to_string()),
        TextRole::Micro,
        Weight::NORMAL,
    )
    .tabular_nums()
    .font_variation_settings(move || {
        let weight = weight();
        SharedString::from(format!(
            "\"wght\" {}, \"opsz\" {}",
            weight.wght, weight.opsz
        ))
    });
    let mut chip = color_transition(view())
        .items_center()
        .justify_center()
        .w(move || -> Length { px(of().chip_inner).into() })
        .h(move || -> Length { px(of().chip_inner).into() })
        .accessibility_elements_hidden(true)
        .text_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(match (ink(), multi) {
                (true, true) => palette.background,
                (true, false) => palette.foreground,
                (false, _) => palette.muted_foreground,
            })
            .into()
        });
    if multi {
        let filled = selected.clone();
        chip = chip
            .rounded(radius(|r| r.item))
            .border_1()
            .border_color(move || -> AdaptiveColor {
                rgba(if selected() { 0 } else { palette().border }).into()
            })
            .bg(move || -> AdaptiveColor {
                rgba(if filled() { palette().foreground } else { 0 }).into()
            });
    }
    let covered = computed(covered);
    let opacity = animated_value(if covered.get_untracked() { 0.0 } else { 1.0 });
    let chip = chip.child(number).bind_opacity(&opacity);
    effect(move || {
        fade(&opacity, if covered.get() { 0.0 } else { 1.0 }, Tier::Fast);
    });
    end_slot(move || of().chip, lift).child(chip)
}

/// 提交箭头,铺满所在的格子。`press` 给出时可点(自定义行)。
fn arrow_layer(
    size: impl Fn() -> Size + Copy + 'static,
    visible: impl Fn() -> bool + 'static,
    press: Option<Rc<dyn Fn()>>,
) -> View {
    let visible = computed(visible);
    let initial = visible.get_untracked();
    let opacity = animated_value(if initial { 1.0 } else { 0.0 });
    let scale = animated_value(if initial { 1.0 } else { 0.6 });
    let submits = press.is_some();
    let icon = dynamic(move || {
        let side = if submits {
            metrics(size(), false).arrow
        } else {
            14.0
        };
        let glyph = if layout_rtl() {
            Glyph::ArrowLeft
        } else {
            Glyph::ArrowRight
        };
        glyph_with(glyph, Some(side), Some(2.0))
    });
    let mut arrow = view()
        .absolute()
        .inset(px(0.0))
        .items_center()
        .justify_center()
        .rounded(radius(|r| r.item))
        .bg(color(|p| p.foreground))
        .text_color(color(|p| p.background))
        .bind_opacity(&opacity)
        .bind_scale(&scale)
        .child(icon);
    arrow = match press {
        Some(press) => arrow
            .role(AccessibilityRole::Button)
            .label("Submit answer")
            .focusable(false)
            .cursor_pointer()
            .pointer_events(move || {
                if visible.get() {
                    PointerEvents::Auto
                } else {
                    PointerEvents::None
                }
            })
            .accessibility_elements_hidden(move || !visible.get())
            .on_press(move |_: &PressEvent| press()),
        None => arrow
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true),
    };
    effect(move || {
        if visible.get() {
            fade(&opacity, 1.0, Tier::Fast);
            travel(&scale, 1.0, Tier::Fast);
        } else {
            fade(&opacity, 0.0, Tier::Fast);
            if reduced_motion() {
                scale.set(0.6);
            } else {
                leave(&scale, 0.6, Tier::Fast);
            }
        }
    });
    arrow
}

/// 文本框:无边框无内边距,随内容增高。`submits` 时 Enter 提交、Shift+Enter 换行。
fn field(
    ctx: Ctx,
    answer: Memo<AskUserAnswer>,
    placeholder: SharedString,
    name: SharedString,
    submits: bool,
    node: ElementRef,
    focused: Signal<bool>,
) -> Editor {
    ctx.field.with(|field| *field = Some(node));
    let value = TextValue::new(
        Prop::bind(move || {
            Some(answer.with(|answer| answer.other_text.clone().unwrap_or_default()))
        }),
        SharedString::default(),
    );
    value
        .bind(editor_text(editor()))
        .element_ref(&node)
        .multiline(true)
        .w(relative(1.0))
        .min_w(px(0.0))
        .h(auto())
        .placeholder(placeholder.to_string())
        .label(name)
        .submit_behavior(if submits {
            SubmitBehavior::Submit
        } else {
            SubmitBehavior::Newline
        })
        .on_change(move |text: &str| value.edit(text, |text| ctx.type_text(&text)))
        .on_submit(move |_: &str| {
            if submits {
                ctx.submit();
            }
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
}

/// 追加在选项后的自定义回答行。
fn other_row(rows: &Rows, size: impl Fn() -> Size + Copy + 'static, row: usize) -> View {
    let ctx = rows.ctx;
    let question = rows.question.clone();
    let answer = rows.answer;
    let selected = rows.selected(row);
    let item = rows.items.item(row, || false, selected.clone());
    let node = element_ref();
    rows.roving.register(row, node);
    let focused = signal(false);
    let hovered = signal(false);
    let tall = signal(false);
    let caret = signal(None::<(u32, u32)>);
    let multi = question.multi();
    let left = question.chip_position == AskUserChipPosition::Left;
    let stacked = question.layout == AskUserLayout::Stacked;
    let filled = computed(selected.clone());
    let arrow_shown = move || !multi && filled.get() && (focused.get() || hovered.get());

    let placeholder = question
        .other_placeholder
        .clone()
        .unwrap_or_else(|| "Type your own answer…".into());
    let (roving, blurring) = (rows.roving.clone(), rows.roving.clone());
    let highlight = rows.highlight.clone();
    let owner = Owner::current();
    let editor = field(
        ctx,
        answer,
        placeholder.clone(),
        placeholder,
        !multi,
        node,
        focused,
    )
    .on_focus(move || {
        roving.has_focus(row);
        if untracked(input_modality) == Some(InputModality::Keyboard) {
            highlight.set(Some(row));
        }
    })
    .on_blur(move || blurring.lost_focus(row, &owner))
    .on_selection_change(move |at: &Selection| caret.set(Some((at.start, at.end))))
    .on_layout(move |bounds: &Bounds<Points>| {
        let line = untracked(|| type_role(TextRole::Body).line_height);
        let next = bounds.size.height.0 > line * 1.5;
        if tall.get_untracked() != next {
            tall.set(next);
        }
    });

    // 方向键只在光标贴着两端时离开文本框
    let keys = rows.clone();
    effect(move || {
        if !focused.get() {
            return;
        }
        let length = answer.with(|answer| {
            answer
                .other_text
                .as_ref()
                .map_or(0, |text| text.encode_utf16().count() as u32)
        });
        // 还没报过光标位置时在末尾
        let (start, end) = caret.get().unwrap_or((length, length));
        let leave_to = |key: &str, at: u32, delta: isize| {
            if start == at && end == at {
                let keys = keys.clone();
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::Always,
                        repeat: true,
                        for_focus: true,
                        ..KeyOptions::default()
                    },
                    move |_| keys.move_to(row as isize + delta),
                );
            }
        };
        leave_to("up", 0, -1);
        leave_to("down", length, 1);
    });

    // 序号位在顶对齐的行里上移
    let lift = move || {
        if tall.get() {
            -5.0
        } else if stacked {
            -1.0
        } else {
            0.0
        }
    };
    let chip = move |covered: bool| {
        chip_slot(
            rows,
            size,
            row,
            selected.clone(),
            move || covered && arrow_shown(),
            lift,
        )
    };
    let submit = move || {
        arrow_layer(size, arrow_shown, Some(Rc::new(move || ctx.submit())))
    };

    // 聚焦且为空时的提示底,有字后并入选中底
    let hint = view()
        .absolute()
        .inset(px(0.0))
        .pointer_events(PointerEvents::None)
        .rounded(radius(|r| r.item))
        .bg(move || -> AdaptiveColor { rgba(palette().surface(3)).into() })
        .border_1()
        .border_color(color(|p| p.border));
    let hinted = computed(move || focused.get() && !filled.get());
    let opacity = animated_value(0.0);
    let hint = hint.bind_opacity(&opacity);
    effect(move || {
        fade(&opacity, if hinted.get() { 1.0 } else { 0.0 }, Tier::Fast);
    });

    let body = view().flex_1().min_w(px(0.0)).child(editor);
    let mut view = row_frame(rows, size, move || tall.get())
        .focusable(false)
        .on_press(move |_: &PressEvent| node.focus())
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(hint)
        .child(left.then(|| chip(false)))
        .child(body);
    view = if !left {
        let chip = chip(true);
        view.child(if multi { chip } else { chip.child(submit()) })
    } else if !multi {
        view.child(end_slot(|| END, lift).child(submit()))
    } else {
        view
    };
    item.attach(view)
}

/// 整题一个文本框。
fn free_field(
    ctx: Ctx,
    size: impl Fn() -> Size + Copy + 'static,
    question: &AskUserQuestion,
    answer: Memo<AskUserAnswer>,
) -> View {
    let of = move || metrics(size(), ctx.wide.get());
    let single_line = question.single_line();
    let node = element_ref();
    let focused = signal(false);
    let hovered = signal(false);
    let filled = computed(move || answer.with(AskUserAnswer::filled));
    let placeholder = question
        .free_text_placeholder
        .clone()
        .unwrap_or_else(|| "Type your answer…".into());
    let editor = field(
        ctx,
        answer,
        placeholder,
        question.title.clone(),
        single_line,
        node,
        focused,
    )
    .auto_focus(true)
    .optional_accessibility_description(move || ctx.error.get())
    .accessibility_state(move || AccessibilityState {
        invalid: ctx.error.with(Option::is_some),
        ..AccessibilityState::default()
    });
    color_transition(view())
        .flex_shrink_0()
        .mt(px(4.0))
        .mx(move || -> Length { px(-of().bleed).into() })
        // 边框常在(透明),出现时内容不挪位
        .px(move || -> Length { px(of().bleed - 1.0).into() })
        .py(move || -> Length { px(of().free_pad - 1.0).into() })
        .min_h(move || -> Length {
            px(if single_line {
                of().free_single
            } else {
                FREE_MULTILINE
            })
            .into()
        })
        .rounded(radius(|r| r.item))
        .cursor(Cursor::Text)
        .border_1()
        .border_color(move || -> AdaptiveColor {
            rgba(if focused.get() && !filled.get() {
                palette().border
            } else {
                0
            })
            .into()
        })
        .bg(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if filled.get() {
                palette.active
            } else if focused.get() {
                palette.surface(3)
            } else if hovered.get() {
                palette.hover
            } else {
                0
            })
            .into()
        })
        .focusable(false)
        .on_press(move |_: &PressEvent| node.focus())
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(editor)
}

/// 页脚一侧的按钮:增删时其余按钮滑到新位置,进出的淡入淡出并缩放。
fn actions(
    order: &'static [&'static str],
    wanted: impl Fn(&str) -> bool + Copy + 'static,
    render: impl Fn(&str) -> AnyElement + 'static,
) -> (impl IntoElement, Signal<Vec<LayoutItem>>) {
    let present = untracked(|| {
        order
            .iter()
            .filter(|key| wanted(key))
            .map(|&key| LayoutItem::new(key))
            .collect::<Vec<_>>()
    });
    let items = signal(present);
    effect(move || {
        let want: Vec<bool> = order.iter().map(|key| wanted(key)).collect();
        untracked(|| {
            let next: Vec<LayoutItem> = items.with(|items| {
                order
                    .iter()
                    .zip(&want)
                    .filter(|&(&key, &want)| want || items.iter().any(|item| *item.key == *key))
                    .map(|(&key, &want)| {
                        let mut item = LayoutItem::new(key);
                        item.leaving = !want;
                        item
                    })
                    .collect()
            });
            if items.with(|items| *items != next) {
                items.set(next);
            }
        });
    });
    // 首次挂载不播
    let mounted = Rc::new(Cell::new(false));
    let shown = mounted.clone();
    let row = layout()
        .items(move || items.get())
        .render(move |key: &SharedString| {
            let key = key.clone();
            let enters = shown.get();
            let scale = animated_value(if enters && !reduced_motion() {
                0.85
            } else {
                1.0
            });
            let child = render(&key);
            effect(move || {
                let leaving = items.with(|items| {
                    items
                        .iter()
                        .any(|item| item.key == key && item.leaving)
                });
                if reduced_motion() {
                    scale.set(1.0);
                } else if leaving {
                    leave(&scale, 0.85, Tier::Fast);
                } else {
                    travel(&scale, 1.0, Tier::Fast);
                }
            });
            view().flex_shrink_0().bind_scale(&scale).child(child)
        })
        .on_exit(move |key: &SharedString| {
            items.update(|items| items.retain(|item| item.key != *key));
        })
        .flex_row()
        .gap(px(8.0));
    request_animation_frame(move |_| mounted.set(true));
    (row, items)
}

fn footer(
    ctx: Ctx,
    size: impl Fn() -> Size + Copy + 'static,
    skip_label: Prop<SharedString>,
    back: Memo<bool>,
    skip: Memo<bool>,
    submit: Memo<bool>,
) -> View {
    let of = move || metrics(size(), ctx.wide.get());
    let mac = shortcut_mac();
    let shown = ctx.shown;
    let label = computed(move || {
        let last = ctx.questions.with(|all| all.len());
        shown.with(|shown| {
            shown.as_ref().map_or_else(SharedString::default, |(index, question)| {
                question.next_label.clone().unwrap_or_else(|| {
                    if index + 1 == last {
                        "Finish".into()
                    } else {
                        "Continue".into()
                    }
                })
            })
        })
    });
    let can_submit = computed(move || {
        shown.with(|shown| {
            shown.as_ref().is_some_and(|(index, question)| {
                ctx.answers.with(|all| {
                    let answer = answer_of(all, &question.id(*index));
                    answer.filled()
                        || (!question.text_mode() && !answer.selected_ids.is_empty())
                })
            })
        })
    });

    let wide = ctx.wide;
    let arrow = move |forward: bool| {
        dynamic(move || {
            let glyph = if forward != layout_rtl() {
                Glyph::ArrowRight
            } else {
                Glyph::ArrowLeft
            };
            glyph_with(glyph, Some(14.0), None)
        })
    };
    // 窄视口收起图标和键帽,图标侧的内边距也要回到文字侧的值,所以整个按钮重建
    let button_for = move |key: &str| -> AnyElement {
        let ghost = || {
            button()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
        };
        match key {
            "back" => dynamic(move || {
                let mut button = ghost()
                    .label(Some("Back".into()))
                    .on_click(move || ctx.back())
                    .child("Back");
                if wide.get() {
                    button = button.leading_icon(view().child(arrow(false)));
                }
                button
            })
            .into_element(),
            "skip" => dynamic(move || {
                let mut button = ghost()
                    .label(move || Some(skip_label.get()))
                    .on_click(move || ctx.skip())
                    .child(text(skip_label).whitespace_nowrap());
                if wide.get() {
                    button = button.trailing_icon(view().child(arrow(true)));
                }
                button
            })
            .into_element(),
            _ => {
                let cap = view()
                    .accessibility_elements_hidden(true)
                    .h(px(18.0))
                    .ms(px(6.0))
                    .px(px(4.0))
                    .justify_center()
                    .items_center()
                    .rounded(px(2.0))
                    .bg(move || -> AdaptiveColor {
                        let background = palette().background;
                        // 0.15 透明度
                        rgba((background & 0xffff_ff00) | 38).into()
                    })
                    .style_when(move || !wide.get(), |style| style.hidden())
                    .child(
                        typed(
                            text(move || SharedString::from(if mac() { "⌘↵" } else { "⌃↵" })),
                            TextRole::Micro,
                            Weight::NORMAL,
                        )
                        .font_family(MONO.family)
                        .whitespace_nowrap(),
                    );
                button()
                    .size(ButtonSize::Compact)
                    .disabled(move || !can_submit.get())
                    .label(move || Some(label.get()))
                    .on_click(move || ctx.submit())
                    .child(text(move || label.get()).whitespace_nowrap())
                    .child(cap)
                    .into_element()
            }
        }
    };

    let (start, started) = actions(&["back"], move |_| back.get(), button_for);
    let (end, ended) = actions(
        &["skip", "submit"],
        move |key| {
            if key == "skip" {
                skip.get()
            } else {
                submit.get()
            }
        },
        button_for,
    );

    let error = ctx.error;
    let message = when(
        move || error.with(Option::is_some),
        move || {
            let opacity = animated_value(0.0);
            let y = animated_value(if reduced_motion() { 0.0 } else { -2.0 });
            fade(&opacity, 1.0, Tier::Fast);
            travel(&y, 0.0, Tier::Fast);
            let message = move || error.get().unwrap_or_default();
            view()
                .min_w(px(0.0))
                .flex_shrink_1()
                .ms(move || -> Length { px(if back.get() { 8.0 } else { 0.0 }).into() })
                .px(move || -> Length { px(if wide.get() { 12.0 } else { 8.0 }).into() })
                .role(AccessibilityRole::Alert)
                .label(message)
                .bind_opacity(&opacity)
                .bind_translate_y(&y)
                .child(
                    typed(text(message), TextRole::Caption, Weight::NORMAL)
                        .text_color(color(|p| p.destructive)),
                )
        },
    );

    view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .pt(px(4.0))
        .pb(move || -> Length { px(of().footer_bottom).into() })
        .px(move || -> Length { px(of().inline).into() })
        // 退场中的按钮也算在场
        .style_when(
            move || started.with(Vec::is_empty) && ended.with(Vec::is_empty),
            |style| style.hidden(),
        )
        .child(
            view()
                .flex_row()
                .flex_1()
                .min_w(px(0.0))
                .items_center()
                .ms(move || -> Length { px(if wide.get() { -12.0 } else { -8.0 }).into() })
                .child(start)
                .child(message),
        )
        .child(
            view()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .me(move || -> Length { px(if wide.get() { -12.0 } else { -8.0 }).into() })
                .child(end),
        )
}

