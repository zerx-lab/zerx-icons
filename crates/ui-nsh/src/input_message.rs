//! InputMessage:对话输入框,带附件、排队、建议和历史回溯;`InputMessageAttach` 打开文件选择器。
//!
//! 应用要在 `nsh.json` 的 `capabilities` 里写 `"picker": true`,否则文件选择器打不开。
//! 手感记录见 `components/input-message/craft.md`。输入法、选区、剪贴板和撤销来自原生输入框。
//! 同组的 [`QueuedStack`] 与 [`MessageScroller`] 在子模块里。

use std::rc::Rc;

use nsh_base::button as base_button;
use nsh_core::LiveRegion;
use nsh_core::element::{Children, Slot, Spawned, input as editor, request_animation_frame};
use nsh_core::keymap::When;
use nsh_core::prelude::*;

use crate::button::{ButtonBox, ButtonSize, ButtonVariant, button, ring};
use crate::field::faded;
use crate::file_thumbnail::ThumbnailFile;
use crate::glyphs::{Glyph, glyph, glyph_with};
use crate::input::{TextValue, editor_text_as};
use crate::primitives::{color_transition, group, highlight, press, swap};
use crate::theme::{Size, color, is_dark, palette, radii, radius, raise_surface, scope_size};
use crate::tokens::{FontWeight as Weight, Shadow};
use crate::tooltip::tooltip;
use crate::typography::{MONO, TextRole, type_role, typed};

mod attachments;
mod queue;
mod region;
mod scroller;
mod stack;
mod suggestions;
#[cfg(test)]
mod tests;

pub use scroller::{
    MessageScroller, MessageScrollerApi, MessageScrollerButton, MessageScrollerContent,
    MessageScrollerEvent, MessageScrollerItem,
};
pub use stack::{QueuedStack, QueuedStackEvent, QueuedStackMetrics, queued_stack_height};

use attachments::{ACCEPT, from_drop, from_paste, merge_files};
use queue::{QueueActions, queue_rows};
use suggestions::{Listbox, suggestions};

const PLACEHOLDER: &str = "Ask anything…";
const DROP_PLACEHOLDER: &str = "Drop files to attach them";
/// 禁用时的不透明度。
const DIMMED: f32 = 0.5;
/// 紧凑档操作行里按钮的高度。
const COMPACT_BUTTON: f32 = 24.0;

/// 回复状态。`Streaming` 与 `Submitted` 算忙。
#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum InputMessageStatus {
    #[default]
    Idle,
    Streaming,
    Submitted,
    Ready,
    Error,
}

impl InputMessageStatus {
    fn busy(self) -> bool {
        matches!(self, Self::Streaming | Self::Submitted)
    }
}

/// 回复结束(出错不算)或从出错状态恢复时发队首。
fn releases(before: Option<InputMessageStatus>, after: Option<InputMessageStatus>) -> bool {
    let busy = |status: Option<InputMessageStatus>| status.is_some_and(InputMessageStatus::busy);
    if busy(before) {
        !busy(after) && after != Some(InputMessageStatus::Error)
    } else {
        before == Some(InputMessageStatus::Error)
            && matches!(
                after,
                Some(InputMessageStatus::Idle | InputMessageStatus::Ready)
            )
    }
}

/// 一条排队消息。
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct QueuedMessage {
    /// 稳定的标识。
    pub id: String,
    /// 文字,可以为空(只有附件)。
    pub text: String,
    /// 附件快照。
    pub files: Vec<ThumbnailFile>,
}

/// The props of [`InputMessage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputMessageProps {
    /// Size step; overrides the surrounding size setting.
    pub size: Prop<Option<Size>>,
    /// Controlled draft text.
    pub value: Prop<Option<SharedString>>,
    /// Initial draft when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder for an empty draft.
    pub placeholder: Prop<Option<SharedString>>,
    /// Accessible name of the text field.
    pub label: Prop<Option<SharedString>>,
    /// Content at the start of the action row.
    pub left_slot: Prop<Option<Slot>>,
    /// Content before the built-in send button.
    pub right_slot: Prop<Option<Slot>>,
    /// Disables typing, sending and file drop.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Rows shown before the field grows.
    #[prop(default = 1)]
    pub min_rows: Prop<u32>,
    /// Height cap in line heights; beyond it the field scrolls.
    #[prop(default = 8)]
    pub max_rows: Prop<u32>,
    /// Clicking empty space in the composer focuses the field.
    #[prop(default = true)]
    pub click_to_focus: Prop<bool>,
    /// Accessible name of the send button.
    pub send_label: Prop<Option<SharedString>>,
    /// Controlled attachment list.
    pub files: Prop<Option<Vec<ThumbnailFile>>>,
    /// Initial attachments when uncontrolled; also turns attachments on.
    pub default_files: Prop<Option<Vec<ThumbnailFile>>>,
    /// Comma-separated MIME types or extensions. Empty accepts anything.
    pub accept: Prop<Option<SharedString>>,
    /// Maximum number of attachments; extras are discarded.
    pub max_files: Prop<Option<u32>>,
    /// Edge length of each attachment tile in pixels.
    pub file_preview_size: Prop<Option<f64>>,
    /// State of the reply.
    pub status: Prop<Option<InputMessageStatus>>,
    /// Controlled list of waiting messages, next one first.
    pub queue: Prop<Option<Vec<QueuedMessage>>>,
    /// Initial queue when uncontrolled.
    pub default_queue: Prop<Option<Vec<QueuedMessage>>>,
    /// Show the built-in queue rows above the field.
    #[prop(default = true)]
    pub show_queue: Prop<bool>,
    /// Sent messages, oldest first, recalled with the up and down arrows.
    #[prop(default)]
    pub history: Prop<Vec<SharedString>>,
    /// A suggested prompt shown as the placeholder with a Tab keycap; Tab fills it in.
    pub placeholder_suggestion: Prop<Option<SharedString>>,
    /// Prompts listed below the action row while the draft is empty.
    #[prop(default)]
    pub suggestions: Prop<Vec<SharedString>>,
}

/// The events of an [`InputMessage`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputMessageEvent {
    /// The draft changed.
    ValueChange(SharedString),
    /// Enter, the send button, or a queued message going out (`queuedId` set).
    Send {
        value: SharedString,
        files: Vec<ThumbnailFile>,
        queued_id: Option<SharedString>,
    },
    /// Attachments were added or removed.
    #[args(files)]
    FilesChange(Vec<ThumbnailFile>),
    /// Enqueue, edit, remove, reorder or dispatch.
    #[args(queue)]
    QueueChange(Vec<QueuedMessage>),
    /// Stop was pressed.
    Stop,
}

/// 受控或非受控的列表:先改自己显示的,父级没接受就写回它的值。
struct Held<T: 'static> {
    shown: Signal<Vec<T>>,
    source: Prop<Option<Vec<T>>>,
    correction: Stored<Option<Spawned<()>>>,
}

impl<T> Clone for Held<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Held<T> {}

impl<T: Clone + PartialEq + 'static> Held<T> {
    fn new(source: Prop<Option<Vec<T>>>, default: Option<Vec<T>>) -> Self {
        let shown = signal(source.get_untracked().or(default).unwrap_or_default());
        effect(move || {
            if let Some(value) = source.get() {
                untracked(|| {
                    if shown.with_untracked(|shown| *shown != value) {
                        shown.set(value);
                    }
                });
            }
        });
        Self {
            shown,
            source,
            correction: stored(None),
        }
    }

    fn get(self) -> Vec<T> {
        self.shown.get()
    }

    fn latest(self) -> Vec<T> {
        self.shown.get_untracked()
    }

    fn set(self, next: Vec<T>, report: impl FnOnce(Vec<T>)) {
        self.shown.set(next.clone());
        report(next);
        if self.source.get_untracked().is_some() {
            if let Some(task) = self.correction.with(Option::take) {
                task.cancel();
            }
            let task = spawn(async move {
                if let Some(value) = self.source.get_untracked()
                    && self.shown.with_untracked(|shown| *shown != value)
                {
                    self.shown.set(value);
                }
            });
            self.correction.with(|slot| *slot = Some(task));
        }
    }
}

/// [`InputMessageAttach`] 从输入框拿到的东西。
#[derive(Clone)]
struct AttachContext {
    pick: Rc<dyn Fn(Option<SharedString>)>,
    disabled: Prop<bool>,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Send,
    Queue,
    Stop,
}

/// 外框那一圈的颜色来源:拖入文件 > 焦点 > 悬停 > 静止。
#[derive(Clone, Copy, PartialEq)]
enum Edge {
    Rest,
    Hover,
    Focus,
    Drag,
}

#[derive(Clone, Copy)]
struct Composer {
    cx: Scope<InputMessageEvent>,
    draft: TextValue,
    files: Held<ThumbnailFile>,
    queue: Held<QueuedMessage>,
    node: ElementRef,
    disabled: Prop<bool>,
    status: Prop<Option<InputMessageStatus>>,
    accept: Prop<Option<SharedString>>,
    max_files: Prop<Option<u32>>,
    default_files: Prop<Option<Vec<ThumbnailFile>>>,
    default_queue: Prop<Option<Vec<QueuedMessage>>>,
    history: Prop<Vec<SharedString>>,
    /// 正在回溯第几条;`None` 不在回溯中。
    history_at: Signal<Option<usize>>,
    /// 进入回溯前的草稿。
    stash: Stored<String>,
    /// 选区(UTF-16)。
    caret: Signal<(u32, u32)>,
    announcement: Signal<SharedString>,
    /// 本输入框给排队消息编的号。
    queued: Stored<u32>,
}

impl Composer {
    fn text(self) -> String {
        self.draft.with(str::to_owned)
    }

    fn empty(self) -> bool {
        self.draft.watch(str::is_empty)
    }

    fn attachable(self) -> bool {
        self.files.source.with(Option::is_some) || self.default_files.with(Option::is_some)
    }

    fn queueable(self) -> bool {
        self.status.get().is_some()
            && (self.queue.source.with(Option::is_some) || self.default_queue.with(Option::is_some))
    }

    fn busy(self) -> bool {
        self.status.get().is_some_and(InputMessageStatus::busy)
    }

    /// 有可发的内容。
    fn ready(self) -> bool {
        !self.disabled.get()
            && (self.draft.watch(|text| !text.trim().is_empty())
                || self.files.shown.with(|files| !files.is_empty()))
    }

    fn set_queue(self, next: Vec<QueuedMessage>) {
        self.queue
            .set(next, |queue| self.cx.emit(InputMessageEvent::QueueChange(queue)));
    }

    fn set_files(self, next: Vec<ThumbnailFile>) {
        self.files
            .set(next, |files| self.cx.emit(InputMessageEvent::FilesChange(files)));
    }

    /// 改草稿而不移焦点。
    fn write(self, value: &str) {
        self.draft
            .edit(value, |value| self.cx.emit(InputMessageEvent::ValueChange(value)));
        let end = value.encode_utf16().count() as u32;
        self.caret.set((end, end));
    }

    /// 程序改草稿:聚焦,光标停在末尾。
    fn fill(self, value: &str) {
        self.write(value);
        let node = self.node;
        let end = self.caret.get_untracked().1;
        node.focus();
        // 新的文字要到下一次提交才进输入框
        request_animation_frame(move |_| node.set_selection(end, end));
    }

    fn add_files(self, added: Vec<ThumbnailFile>, narrowed: Option<&str>) {
        if !self.attachable() || self.disabled.get_untracked() {
            return;
        }
        let accept = self.accept.get_untracked();
        if let Some(next) = merge_files(
            &self.files.latest(),
            added,
            accept.as_deref().unwrap_or(ACCEPT),
            narrowed,
            self.max_files.get_untracked(),
        ) {
            self.set_files(next);
        }
    }

    fn submit(self) {
        let text = self.text().trim().to_owned();
        let files = self.files.latest();
        if self.disabled.get_untracked() || (text.is_empty() && files.is_empty()) {
            return;
        }
        self.history_at.set(None);
        if self.queueable() && self.busy() {
            let number = self.queued.with(|number| {
                *number += 1;
                *number
            });
            let mut queue = self.queue.latest();
            let had_files = !files.is_empty();
            queue.push(QueuedMessage {
                id: format!("zx-queued-{number}"),
                text,
                files,
            });
            self.set_queue(queue);
            if had_files {
                self.set_files(Vec::new());
            }
            self.fill("");
        } else {
            self.cx.emit(InputMessageEvent::Send {
                value: text.into(),
                files,
                queued_id: None,
            });
        }
    }

    /// 一次只发一条;使用者在 `onSend` 里把状态置回忙,下一轮结束再发下一条。
    fn dispatch(self) {
        let mut queue = self.queue.latest();
        if queue.is_empty() {
            return;
        }
        let head = queue.remove(0);
        let left = queue.len();
        self.set_queue(queue);
        self.announcement.set(if left == 0 {
            "Queued message sent.".into()
        } else {
            format!("Queued message sent. {left} left in queue.").into()
        });
        self.cx.emit(InputMessageEvent::Send {
            value: head.text.into(),
            files: head.files,
            queued_id: Some(head.id.into()),
        });
    }

    fn edit_queued(self, id: &str) {
        let mut queue = self.queue.latest();
        let Some(at) = queue.iter().position(|item| item.id == id) else {
            return;
        };
        let item = queue.remove(at);
        self.history_at.set(None);
        self.set_queue(queue);
        if self.attachable() {
            let mut files = item.files;
            if let Some(max) = self.max_files.get_untracked() {
                files.truncate(max as usize);
            }
            self.set_files(files);
        }
        self.fill(&item.text);
    }

    fn remove_queued(self, id: &str) {
        let mut queue = self.queue.latest();
        queue.retain(|item| item.id != id);
        self.set_queue(queue);
    }

    fn move_queued(self, id: &str, to: usize) {
        let mut queue = self.queue.latest();
        let Some(at) = queue.iter().position(|item| item.id == id) else {
            return;
        };
        if to >= queue.len() || to == at {
            return;
        }
        let item = queue.remove(at);
        queue.insert(to, item);
        self.set_queue(queue);
    }

    /// ↑ 该回溯更早的一条:光标前没有换行,且还没到最旧。
    fn recalls_older(self) -> bool {
        let start = self.caret.get().0 as usize;
        self.history.with(|history| !history.is_empty())
            && self.history_at.get() != Some(0)
            && self.draft.watch(|text| {
                text.encode_utf16()
                    .take(start)
                    .all(|unit| unit != u16::from(b'\n'))
            })
    }

    /// ↓ 该回到更新的一条:在回溯中且光标后没有换行。
    fn recalls_newer(self) -> bool {
        let end = self.caret.get().1 as usize;
        self.history_at.get().is_some()
            && self.draft.watch(|text| {
                text.encode_utf16()
                    .skip(end)
                    .all(|unit| unit != u16::from(b'\n'))
            })
    }

    fn older(self) {
        let history = self.history.get_untracked();
        let at = match self.history_at.get_untracked() {
            None => {
                let draft = self.text();
                self.stash.with(|stash| *stash = draft);
                history.len().checked_sub(1)
            }
            Some(at) => at.checked_sub(1),
        };
        let Some((at, text)) = at.and_then(|at| Some((at, history.get(at)?))) else {
            return;
        };
        self.history_at.set(Some(at));
        self.fill(text);
    }

    fn newer(self) {
        let history = self.history.get_untracked();
        let Some(at) = self.history_at.get_untracked() else {
            return;
        };
        match history.get(at + 1) {
            Some(text) => {
                self.history_at.set(Some(at + 1));
                self.fill(text);
            }
            None => {
                self.history_at.set(None);
                let stash = self.stash.with(|stash| stash.clone());
                self.fill(&stash);
            }
        }
    }
}

fn lift_shadow() -> [Shadow; 1] {
    [Shadow {
        inset: false,
        x: 0.0,
        y: 1.0,
        blur: 1.0,
        spread: -0.5,
        color: if is_dark() { 0x0000_002E } else { 0x0000_000F },
    }]
}

/// A chat composer with an auto-growing field, attachments, suggested prompts and a send button.
#[component]
pub fn InputMessage(props: InputMessageProps, cx: Scope<InputMessageEvent>) -> impl IntoElement {
    let InputMessageProps {
        size,
        value,
        default_value,
        placeholder,
        label,
        left_slot,
        right_slot,
        disabled,
        min_rows,
        max_rows,
        click_to_focus,
        send_label,
        files,
        default_files,
        accept,
        max_files,
        file_preview_size,
        status,
        queue,
        default_queue,
        show_queue,
        history,
        placeholder_suggestion,
        suggestions: suggested,
    } = props;
    let size = scope_size(move || size.get());
    let sized: Prop<Option<Size>> = Prop::bind(move || Some(size()));
    let compact = move || size() == Size::Compact;
    // 输入框是第 2 层表面,插槽里的弹层在它之上抬高
    let level = raise_surface(|| 1);
    provide_context(ButtonBox {
        height: Prop::bind(move || compact().then_some(COMPACT_BUTTON)),
        caption: true,
    });

    let composer = Composer {
        cx,
        draft: TextValue::new(value, default_value.get_untracked()),
        files: Held::new(files, default_files.get_untracked()),
        queue: Held::new(queue, default_queue.get_untracked()),
        node: element_ref(),
        disabled,
        status,
        accept,
        max_files,
        default_files,
        default_queue,
        history,
        history_at: signal(None),
        stash: stored(String::new()),
        caret: signal((0, 0)),
        announcement: signal(SharedString::default()),
        queued: stored(0),
    };
    let node = composer.node;
    composer.caret.set({
        let end = composer.text().encode_utf16().count() as u32;
        (end, end)
    });

    let previous = stored(status.get_untracked());
    effect(move || {
        let next = status.get();
        untracked(|| {
            let before = previous.with(|previous| std::mem::replace(previous, next));
            if releases(before, next) && composer.queueable() {
                composer.dispatch();
            }
        });
    });

    // 监听在组件体之后才登记,挂载后再看
    let listening = signal(false);
    spawn(async move { listening.set(cx.has_listeners()) });

    provide_context(AttachContext {
        pick: Rc::new(move |narrowed: Option<SharedString>| {
            let accept = narrowed.clone().or_else(|| composer.accept.get_untracked());
            attachments::pick(
                composer.max_files.get_untracked() != Some(1),
                accept.as_deref().unwrap_or(ACCEPT),
                move |files| composer.add_files(files, narrowed.as_deref()),
            );
        }),
        disabled,
    });

    let dragging = signal(false);
    let focused = signal(false);
    let hovered = signal(false);
    let edge = computed(move || {
        if dragging.get() {
            Edge::Drag
        } else if focused.get() {
            Edge::Focus
        } else if hovered.get() && click_to_focus.get() && !disabled.get() {
            Edge::Hover
        } else {
            Edge::Rest
        }
    });

    let ghost = computed(move || {
        !dragging.get()
            && composer.empty()
            && placeholder_suggestion.with(|text| text.as_ref().is_some_and(|text| !text.is_empty()))
    });
    let suggestion = move || placeholder_suggestion.get().unwrap_or_default();

    let listbox = {
        let group = group();
        Listbox {
            highlight: highlight(group.clone()),
            group,
        }
    };
    let options = stored(Vec::<ElementRef>::new());
    let list_open = computed(move || composer.empty() && suggested.with(|list| !list.is_empty()));
    let highlighted = {
        let highlight = listbox.highlight.clone();
        computed(move || highlight.active().filter(|_| list_open.get()))
    };
    let lit = {
        let highlight = listbox.highlight.clone();
        move |index: Option<usize>| highlight.set(index)
    };
    let take: Rc<dyn Fn(usize)> = Rc::new(move |index| {
        if let Some(text) = suggested.with_untracked(|list| list.get(index).cloned()) {
            composer.fill(&text);
        }
    });

    // ---- 文本框 ----
    let lines = move |rows: u32| rows as f32 * type_role(TextRole::Subtitle).line_height;
    let pad = move || if compact() { 6.0 } else { 8.0 };
    // 聚焦时只绑定真会处理的键,其余照常走焦点顺序和光标移动;组合中的按键不触发绑定
    effect({
        let lit = lit.clone();
        move || {
            if !focused.get() || composer.disabled.get() {
                return;
            }
            let bind = |key: &str, run: Box<dyn Fn()>| {
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::Always,
                        repeat: true,
                        for_focus: true,
                        ..Default::default()
                    },
                    move |_| run(),
                );
            };
            if composer.empty()
                && let Some(text) = placeholder_suggestion.get()
                && !text.is_empty()
            {
                bind("tab", Box::new(move || composer.fill(&text)));
            }
            let at = highlighted.get();
            if list_open.get() {
                let lit = lit.clone();
                let last = suggested.with(Vec::len).saturating_sub(1);
                let next = at.map_or(0, |at| (at + 1).min(last));
                bind("down", Box::new(move || lit(Some(next))));
            } else if composer.recalls_newer() {
                bind("down", Box::new(move || composer.newer()));
            }
            if let Some(at) = at {
                let previous = lit.clone();
                bind("up", Box::new(move || previous(at.checked_sub(1))));
                let lit = lit.clone();
                bind("escape", Box::new(move || lit(None)));
            } else if composer.recalls_older() {
                bind("up", Box::new(move || composer.older()));
            }
        }
    });
    let submit = {
        let take = take.clone();
        move |_: &str| match highlighted.get_untracked() {
            Some(index) => take(index),
            None => composer.submit(),
        }
    };
    let changed = {
        let lit = lit.clone();
        move |text: &str| {
            composer.history_at.set(None);
            lit(None);
            composer
                .draft
                .edit(text, |text| composer.cx.emit(InputMessageEvent::ValueChange(text)));
        }
    };
    let blurred = {
        let lit = lit.clone();
        move || {
            focused.set(false);
            lit(None);
        }
    };
    let active = {
        let highlight = listbox.highlight.clone();
        move || {
            highlight
                .active()
                .filter(|_| list_open.get())
                .and_then(|index| options.with(|options| options.get(index).copied()))
        }
    };
    let area = composer
        .draft
        .bind(editor_text_as(editor(), TextRole::Subtitle))
        .element_ref(&node)
        .multiline(true)
        .placeholder(move || {
            if dragging.get() {
                DROP_PLACEHOLDER.to_owned()
            } else if ghost.get() {
                String::new()
            } else {
                placeholder
                    .get()
                    .map_or_else(|| PLACEHOLDER.to_owned(), |text| text.to_string())
            }
        })
        .disabled(move || disabled.get())
        .submit_behavior(SubmitBehavior::Submit)
        .on_submit(submit)
        .on_change(changed)
        .on_selection_change(move |selection: &Selection| {
            composer.caret.set((selection.start, selection.end));
        })
        .on_paste(move |paste: &nsh_core::PasteEvent| {
            composer.add_files(from_paste(paste), None);
        })
        .on_focus(move || focused.set(true))
        .on_blur(blurred)
        .label(move || label.get().unwrap_or_else(|| "Message".into()))
        .accessibility_description(move || {
            if ghost.get() {
                SharedString::from(format!(
                    "Suggested prompt: {}. Press Tab to fill it in.",
                    suggestion()
                ))
            } else {
                SharedString::default()
            }
        })
        .accessibility_active_descendant(active)
        .w_full()
        .min_w(px(0.0))
        .min_h(move || -> Length {
            let rows = min_rows.get().max(1);
            px((lines(rows) + 2.0 * pad()).min(lines(max_rows.get().max(1)))).into()
        })
        .max_h(move || -> Length { px(lines(max_rows.get().max(1))).into() })
        .py(move || -> Length { px(pad()).into() })
        .px(move || -> Length { px(pad()).into() });

    let ghost_layer = move || {
        typed(view(), TextRole::Subtitle, Weight::NORMAL)
            .absolute()
            .inset(px(0.0))
            .overflow_hidden()
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .p(move || -> Length { px(pad()).into() })
            .text_color(color(|p| p.muted_foreground))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .min_w(px(0.0))
                    .h(move || -> Length { px(lines(1)).into() })
                    .child(text(suggestion).min_w(px(0.0)).truncate())
                    .child(
                        view()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .min_w(px(18.0))
                            .h(px(18.0))
                            .px(px(4.0))
                            .rounded(px(2.0))
                            .relative()
                            .top(px(-1.0))
                            .bg(move || -> AdaptiveColor {
                                rgba(faded(palette().foreground, 0.08)).into()
                            })
                            .child(text("Tab").font_family(MONO.family).text_size(px(11.0))),
                    ),
            )
    };
    let field = view()
        .relative()
        .child(area)
        .child(when(move || ghost.get(), ghost_layer));

    // ---- 操作行 ----
    let mode = computed(move || {
        if composer.busy() && composer.ready() && composer.queueable() {
            Mode::Queue
        } else if composer.busy() && listening.get() {
            Mode::Stop
        } else {
            Mode::Send
        }
    });
    let send_disabled = computed(move || match mode.get() {
        Mode::Queue => false,
        Mode::Stop => disabled.get(),
        Mode::Send => !composer.ready(),
    });
    let send = {
        let pressing = press();
        let send_hovered = signal(false);
        let side = move || if compact() { 24.0 } else { 28.0 };
        let arrow = move || if compact() { 15.0 } else { 19.0 };
        base_button()
            .disabled(move || send_disabled.get())
            .accessibility_label(move || match mode.get() {
                Mode::Send => send_label.get().unwrap_or_else(|| "Send".into()),
                Mode::Queue => "Queue message".into(),
                Mode::Stop => "Stop".into(),
            })
            .on_press(move || {
                if mode.get_untracked() == Mode::Stop {
                    composer.cx.emit(InputMessageEvent::Stop);
                } else {
                    // 组合中的文字先落定,清空草稿时才不会被挡住
                    composer.node.commit_composition();
                    composer.submit();
                    composer.node.focus();
                }
            })
            .on_press_down(move || pressing.down())
            .on_press_up(move || pressing.release())
            .on_mouse_enter(move |_: &MouseEvent| send_hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| send_hovered.set(false))
            .focus_visible(ring)
            .relative()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w(move || -> Length { px(side()).into() })
            .h(move || -> Length { px(side()).into() })
            .rounded(radius(|r| r.control))
            .text_color(color(|p| p.background))
            .opacity(move || {
                if send_disabled.get() {
                    DIMMED
                } else {
                    1.0
                }
            })
            .style_when(
                move || !send_disabled.get(),
                |style| style.cursor(Cursor::Pointer),
            )
            .child(
                color_transition(pressing.surface())
                    .rounded(radius(|r| r.control))
                    .bg(move || -> AdaptiveColor {
                        let p = palette();
                        rgba(if pressing.pressed() {
                            p.primary_active
                        } else if send_hovered.get() && !send_disabled.get() {
                            p.primary_hover
                        } else {
                            p.foreground
                        })
                        .into()
                    }),
            )
            .child(view().relative().child(swap(
                move || mode.get() == Mode::Stop,
                dynamic(move || glyph_with(Glyph::ArrowUp, Some(arrow()), None)),
                view()
                    .w(px(12.0))
                    .h(px(12.0))
                    .rounded(px(3.0))
                    .bg(color(|p| p.background)),
            )))
    };
    let footer = view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(move || -> Length { px(if compact() { 6.0 } else { 8.0 }).into() })
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .min_w(px(0.0))
                .child(left_slot.place(|place| place)),
        )
        .child(
            view()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .gap(px(6.0))
                .child(right_slot.place(|place| place))
                .child(send),
        );

    // ---- 外框 ----
    let shadow = dynamic(move || {
        let layer = view()
            .absolute()
            .inset(px(0.0))
            .pointer_events(PointerEvents::None)
            .rounded(radius(|r| r.container));
        if edge.get() == Edge::Rest {
            layer.shadow(crate::theme::box_shadows(palette().shadow(2)))
        } else {
            layer.shadow(crate::theme::box_shadows(&lift_shadow()))
        }
    });
    // 只换颜色的 1px 外圈,画在框外,任何状态都不变粗
    let ring_layer = color_transition(view())
        .absolute()
        .inset(px(-1.0))
        .pointer_events(PointerEvents::None)
        .rounded(move || -> Length { px(radii().container + 1.0).into() })
        .border_1()
        .border_color(move || -> AdaptiveColor {
            let p = palette();
            rgba(match edge.get() {
                Edge::Rest => 0,
                Edge::Hover => p.border,
                Edge::Focus => faded(p.foreground, 0.2),
                Edge::Drag => p.accent,
            })
            .into()
        });

    let pick = move |value: Vec<ThumbnailFile>| composer.add_files(value, None);
    let droppable = move || composer.attachable() && !disabled.get_untracked();
    let remove_file: Rc<dyn Fn(&str)> = Rc::new(move |key: &str| {
        let mut files = composer.files.latest();
        files.retain(|file| *attachments::file_key(file) != *key);
        composer.set_files(files);
    });
    let actions = QueueActions {
        edit: Rc::new(move |id| composer.edit_queued(id)),
        remove: Rc::new(move |id| composer.remove_queued(id)),
        move_to: Rc::new(move |id, to| composer.move_queued(id, to)),
        focus_field: Rc::new(move || node.focus()),
    };
    let preview = move || file_preview_size.get().map_or(80.0, |size| size as f32);

    view()
        .relative()
        .w_full()
        .flex_shrink_0()
        .gap(px(4.0))
        .p(px(8.0))
        .rounded(radius(|r| r.container))
        .bg(move || -> AdaptiveColor { rgba(palette().surface(level.get())).into() })
        .text_color(color(|p| p.foreground))
        .opacity(move || if disabled.get() { DIMMED } else { 1.0 })
        .pointer_events(move || {
            if disabled.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .style_when(
            move || click_to_focus.get(),
            |style| style.cursor(Cursor::Text),
        )
        .on_press(move |_: &PressEvent| {
            if click_to_focus.get_untracked() && !disabled.get_untracked() {
                node.focus();
            }
        })
        .focusable(false)
        .on_mouse_enter(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_file_drag_enter(move |_: &FileDragEvent| {
            if droppable() {
                dragging.set(true);
            }
        })
        .on_file_drag_leave(move || dragging.set(false))
        .on_file_drop(move |event: &FileDropEvent| {
            dragging.set(false);
            if droppable() {
                pick(from_drop(event));
            }
        })
        .child(shadow)
        .child(ring_layer)
        .child(when(
            move || composer.queueable() && show_queue.get(),
            move || {
                queue_rows(
                    move || composer.queue.get(),
                    move || composer.queue.shown.with(|queue| !queue.is_empty()),
                    actions.clone(),
                    sized,
                )
            },
        ))
        .child(when(
            move || composer.attachable(),
            move || {
                attachments::attachments(
                    move || composer.files.get(),
                    preview,
                    remove_file.clone(),
                    Rc::new(move || node.focus()),
                )
            },
        ))
        .child(field)
        .child(footer)
        .child(when(
            move || suggested.with(|list| !list.is_empty()),
            move || {
                suggestions(
                    suggested,
                    move || composer.empty(),
                    listbox.clone(),
                    options,
                    sized,
                    take.clone(),
                )
            },
        ))
        .child(
            view()
                .absolute()
                .w(px(1.0))
                .h(px(1.0))
                .overflow_hidden()
                .role(AccessibilityRole::Status)
                .accessibility_live_region(|| LiveRegion::Polite)
                .label(move || composer.announcement.get()),
        )
}

/// The props of [`InputMessageAttach`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputMessageAttachProps {
    /// Narrows the accepted types for this picker only.
    pub accept: Prop<Option<SharedString>>,
    /// Accessible name and tooltip.
    pub label: Prop<Option<SharedString>>,
    /// Icon of the ghost button; a plus by default.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The button that opens the composer's file picker; put it in one of its slots.
#[component]
pub fn InputMessageAttach(props: InputMessageAttachProps) -> impl IntoElement {
    let InputMessageAttachProps {
        accept,
        label,
        children,
    } = props;
    let context = use_context::<AttachContext>();
    let disabled = {
        let context = context.clone();
        move || context.as_ref().is_some_and(|context| context.disabled.get())
    };
    let name = move || label.get().unwrap_or_else(|| "Attach files".into());
    let icon = if children.get_untracked().is_empty() {
        glyph(Glyph::Plus).into_element()
    } else {
        children.into_element().into_element()
    };
    tooltip().content(name).child(
        button()
            .variant(ButtonVariant::Ghost)
            .size(Some(ButtonSize::IconCompact))
            .label(move || Some(name()))
            .disabled(disabled)
            .on_click(move || {
                if let Some(context) = &context {
                    (context.pick)(accept.get_untracked());
                }
            })
            .child(icon),
    )
}
