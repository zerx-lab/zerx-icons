//! `InputMessage`:对话输入框,带附件、排队、建议和历史回溯;`InputMessageAttach` 打开文件选择器。
//! 手感记录见 `components/input-message/craft.md`。编辑能力(IME、选区、剪贴板、撤销)来自
//! `gpui_kit::base` 的文本框。
//!
//! ```ignore
//! InputMessage::new("chat")
//!     .left_slot(InputMessageAttach::new("attach"))
//!     .on_files_change(|_, _, _| {})
//!     .on_send(|text, files, queued_id, _, _| {})
//! ```
//!
//! 与网页的差别:PDF 不渲染首页;缩略图和按钮不能缩放,进出只淡入淡出;紧凑档只有发送与添加附件
//! 两个内置按钮压到 24 高。

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::base::input::{
    Enter, Escape, IndentInline, InputAccessibility, InputBase, InputBaseState, MoveDown, MoveUp,
    OutdentInline, Position, TextareaMode, TextareaState,
};
use gpui_kit::base::{Button as BaseButton, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, BoxShadow, CursorStyle, ElementId, Entity, ExternalPaths, FocusHandle,
    Focusable as _, KeyDownEvent, MouseButton, MouseDownEvent, PathPromptOptions, Pixels, Role,
    SharedString, Window, div, point, px,
};

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::dialog::provide;
use crate::file_thumbnail::{Attachment, FileThumbnail};
use crate::glyphs::{Glyph, glyph};
use crate::input::{TOUCH_FONT, TextSync, keep_unfocused, sync_text, use_text};
use crate::primitives::{
    Group, Highlight, Layout, MONO, TextExt as _, TextRole, Tier, Weight, ease, layout_group,
    layout_item, press, swap, translate,
};
use crate::queued_stack::{Kept, QueuedMessage, keep_exiting};
use crate::region::region;
use crate::selection::{PointerPhase, child_id, measure, pointer_area};
use crate::theme::{
    ActiveZx as _, ZxSize, box_shadows, color, color_alpha, focus_ring, resolve_size, scoped,
};
use crate::tooltip::{Tooltip, TooltipGroup};

/// 默认接受的类型。
const ACCEPT: &str = "image/png,image/jpeg,application/pdf";
const PLACEHOLDER: &str = "Ask anything…";
const DROP_PLACEHOLDER: &str = "Drop files to attach them";

/// 回复进行到哪一步。`Submitted` 与 `Streaming` 是忙态。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputMessageStatus {
    #[default]
    Idle,
    Submitted,
    Streaming,
    Ready,
    Error,
}

impl InputMessageStatus {
    fn is_busy(self) -> bool {
        matches!(self, Self::Submitted | Self::Streaming)
    }
}

type TextHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type SendHandler = Rc<dyn Fn(&str, &[Attachment], Option<&str>, &mut Window, &mut App)>;
type FilesHandler = Rc<dyn Fn(&[Attachment], &mut Window, &mut App)>;
type QueueHandler = Rc<dyn Fn(&[QueuedMessage], &mut Window, &mut App)>;
type StopHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// 对话输入框。草稿、附件、队列默认由组件保存,传 [`Self::value`] 等变成受控。
/// 组件发送后不自己清空草稿和附件。
#[derive(IntoElement)]
pub struct InputMessage {
    id: ElementId,
    size: Option<ZxSize>,
    value: Option<SharedString>,
    default_value: SharedString,
    placeholder: Option<SharedString>,
    label: SharedString,
    left: Vec<AnyElement>,
    right: Vec<AnyElement>,
    disabled: bool,
    min_rows: usize,
    max_rows: usize,
    click_to_focus: bool,
    send_label: SharedString,
    files: Option<Vec<Attachment>>,
    default_files: Option<Vec<Attachment>>,
    accept: SharedString,
    max_files: Option<usize>,
    preview_size: Pixels,
    status: Option<InputMessageStatus>,
    queue: Option<Vec<QueuedMessage>>,
    default_queue: Option<Vec<QueuedMessage>>,
    show_queue: bool,
    history: Vec<SharedString>,
    suggestion: Option<SharedString>,
    suggestions: Vec<SharedString>,
    on_value_change: Option<TextHandler>,
    on_send: Option<SendHandler>,
    on_files_change: Option<FilesHandler>,
    on_queue_change: Option<QueueHandler>,
    on_stop: Option<StopHandler>,
}

impl InputMessage {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: None,
            value: None,
            default_value: SharedString::default(),
            placeholder: None,
            label: "Message".into(),
            left: Vec::new(),
            right: Vec::new(),
            disabled: false,
            min_rows: 1,
            max_rows: 8,
            click_to_focus: true,
            send_label: "Send".into(),
            files: None,
            default_files: None,
            accept: ACCEPT.into(),
            max_files: None,
            preview_size: px(80.),
            status: None,
            queue: None,
            default_queue: None,
            show_queue: true,
            history: Vec::new(),
            suggestion: None,
            suggestions: Vec::new(),
            on_value_change: None,
            on_send: None,
            on_files_change: None,
            on_queue_change: None,
            on_stop: None,
        }
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 受控的草稿。
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// Enter、发送按钮或出队时调用:去掉首尾空白的文字、附件,以及出队消息的 id。
    pub fn on_send(
        mut self,
        handler: impl Fn(&str, &[Attachment], Option<&str>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_send = Some(Rc::new(handler));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// 可访问名称,默认 `Message`。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// 操作行左侧;可多次调用。
    pub fn left_slot(mut self, element: impl IntoElement) -> Self {
        self.left.push(element.into_any_element());
        self
    }

    /// 发送按钮左边;可多次调用。
    pub fn right_slot(mut self, element: impl IntoElement) -> Self {
        self.right.push(element.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 默认 1。首次建立时生效。
    pub fn min_rows(mut self, rows: usize) -> Self {
        self.min_rows = rows.max(1);
        self
    }

    /// 默认 8,超过后内部滚动。首次建立时生效。
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = rows;
        self
    }

    /// 默认开:点外框空白处聚焦文本框。
    pub fn click_to_focus(mut self, click: bool) -> Self {
        self.click_to_focus = click;
        self
    }

    pub fn send_label(mut self, label: impl Into<SharedString>) -> Self {
        self.send_label = label.into();
        self
    }

    /// 受控的附件;要同时给 [`Self::on_files_change`]。
    pub fn files(mut self, files: impl IntoIterator<Item = Attachment>) -> Self {
        self.files = Some(files.into_iter().collect());
        self
    }

    /// 非受控附件的初值,同时启用附件。
    pub fn default_files(mut self, files: impl IntoIterator<Item = Attachment>) -> Self {
        self.default_files = Some(files.into_iter().collect());
        self
    }

    /// 有它(或 [`Self::default_files`])才启用附件。
    pub fn on_files_change(
        mut self,
        handler: impl Fn(&[Attachment], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_files_change = Some(Rc::new(handler));
        self
    }

    /// 逗号分隔的 MIME、`type/*` 或 `.ext`;空串收任意。
    pub fn accept(mut self, accept: impl Into<SharedString>) -> Self {
        self.accept = accept.into();
        self
    }

    pub fn max_files(mut self, max: usize) -> Self {
        self.max_files = Some(max);
        self
    }

    /// 缩略图边长,默认 80。
    pub fn file_preview_size(mut self, size: Pixels) -> Self {
        self.preview_size = size;
        self
    }

    pub fn status(mut self, status: impl Into<Option<InputMessageStatus>>) -> Self {
        self.status = status.into();
        self
    }

    /// 忙且不可排队时,发送按钮变成停止。
    pub fn on_stop(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_stop = Some(Rc::new(handler));
        self
    }

    /// 受控的队列;要同时给 [`Self::on_queue_change`]。
    pub fn queue(mut self, queue: impl IntoIterator<Item = QueuedMessage>) -> Self {
        self.queue = Some(queue.into_iter().collect());
        self
    }

    /// 非受控队列的初值,同时启用排队。
    pub fn default_queue(mut self, queue: impl IntoIterator<Item = QueuedMessage>) -> Self {
        self.default_queue = Some(queue.into_iter().collect());
        self
    }

    /// 排队要 [`Self::status`] 加上它或 [`Self::default_queue`]。
    pub fn on_queue_change(
        mut self,
        handler: impl Fn(&[QueuedMessage], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_queue_change = Some(Rc::new(handler));
        self
    }

    /// 默认显示内置队列行;用 [`crate::QueuedStack`] 时传 `false`。
    pub fn show_queue(mut self, show: bool) -> Self {
        self.show_queue = show;
        self
    }

    /// 已发送的消息(旧 → 新),供 ↑ / ↓ 回溯。
    pub fn history(mut self, history: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.history = history.into_iter().map(Into::into).collect();
        self
    }

    /// 空草稿时显示、按 Tab 填入的建议。
    pub fn placeholder_suggestion(mut self, suggestion: impl Into<SharedString>) -> Self {
        let suggestion = suggestion.into();
        self.suggestion = (!suggestion.is_empty()).then_some(suggestion);
        self
    }

    /// 空草稿时显示在操作行下面的建议列表。
    pub fn suggestions(
        mut self,
        suggestions: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.suggestions = suggestions.into_iter().map(Into::into).collect();
        self
    }
}

// ------------------------------------------------------------------------------------------------
// 添加附件按钮

#[derive(Clone)]
struct AttachScope {
    pick: Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>,
    disabled: bool,
    compact: bool,
}

thread_local! {
    static ATTACH: RefCell<Vec<AttachScope>> = const { RefCell::new(Vec::new()) };
}

/// 打开文件选择器的按钮,放进 [`InputMessage`] 的插槽里。
#[derive(IntoElement)]
pub struct InputMessageAttach {
    id: ElementId,
    label: SharedString,
    accept: Option<SharedString>,
    child: Option<AnyElement>,
}

impl InputMessageAttach {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Attach files".into(),
            accept: None,
            child: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// 只收窄这一次选择。
    pub fn accept(mut self, accept: impl Into<SharedString>) -> Self {
        self.accept = Some(accept.into());
        self
    }

    /// 换掉默认的加号图标。
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }
}

impl RenderOnce for InputMessageAttach {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let scope = ATTACH.with_borrow(|stack| stack.last().cloned());
        let accept = self.accept;
        let mut button = Button::new(child_id(&self.id, "zx-attach"))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconCompact)
            .label(self.label.clone())
            .child(
                self.child
                    .unwrap_or_else(|| glyph(Glyph::Plus).into_any_element()),
            );
        if let Some(scope) = scope {
            button = button
                .disabled(scope.disabled)
                .when(scope.compact, |button| button.w(px(24.)).h(px(24.)))
                .on_click(move |_, window, cx| (scope.pick)(accept.clone(), window, cx));
        }
        Tooltip::new(self.id).content(self.label).child(button)
    }
}

/// `accept` 为空或含 `*/*` 收任意;`type/*` 按前缀;`.ext` 按扩展名;其余按 MIME 全等。
fn accepts(file: &Attachment, accept: &str) -> bool {
    if accept.trim().is_empty() {
        return true;
    }
    let mime = file.mime().to_ascii_lowercase();
    let name = file.name().to_ascii_lowercase();
    accept.split(',').any(|rule| {
        let rule = rule.trim().to_ascii_lowercase();
        match rule.as_str() {
            "" => false,
            "*/*" => true,
            _ => match rule.strip_suffix('*').filter(|kind| kind.ends_with('/')) {
                Some(kind) => mime.starts_with(kind),
                None if rule.starts_with('.') => name.ends_with(&rule),
                None => mime == rule,
            },
        }
    })
}

/// 把 `added` 并进 `current`:过滤类型、按文件身份去重,超过上限保留前面的。
fn merge_files(
    current: &[Attachment],
    added: impl IntoIterator<Item = Attachment>,
    accept: &str,
    narrowed: Option<&str>,
    max: Option<usize>,
) -> Vec<Attachment> {
    let mut next = current.to_vec();
    for file in added {
        if !next.contains(&file)
            && accepts(&file, accept)
            && narrowed.is_none_or(|narrowed| accepts(&file, narrowed))
        {
            next.push(file);
        }
    }
    if let Some(max) = max {
        next.truncate(max);
    }
    next
}

// ------------------------------------------------------------------------------------------------
// 状态与动作

struct RowDrag {
    id: SharedString,
    start: f32,
    /// 按下处离行顶的距离。
    grab: f32,
    active: bool,
}

#[derive(Default)]
struct State {
    draft: SharedString,
    files: Vec<Attachment>,
    queue: Vec<QueuedMessage>,
    /// 历史回溯中的下标,与进入前的草稿。
    history_index: Option<usize>,
    stash: SharedString,
    dragging: bool,
    hovered: bool,
    status: Option<InputMessageStatus>,
    announcement: SharedString,
    serial: u64,
    shown_files: Vec<Kept<Attachment>>,
    shown_rows: Vec<Kept<QueuedMessage>>,
    layouts: [Layout; 2],
    row_focus: HashMap<SharedString, FocusHandle>,
    badge_focus: HashMap<SharedString, FocusHandle>,
    drag: Option<RowDrag>,
    /// 指针下的缩略图与队列行。
    hovered_file: Option<SharedString>,
    hovered_row: Option<SharedString>,
}

struct Ctx {
    state: Entity<State>,
    field: Entity<InputBaseState<TextareaMode>>,
    disabled: bool,
    status: Option<InputMessageStatus>,
    queueable: bool,
    attachable: bool,
    accept: SharedString,
    max_files: Option<usize>,
    history: Vec<SharedString>,
    on_value_change: Option<TextHandler>,
    on_send: Option<SendHandler>,
    on_files_change: Option<FilesHandler>,
    on_queue_change: Option<QueueHandler>,
}

impl Ctx {
    /// 程序写入草稿:同步文本框并把光标放到末尾。
    fn set_draft(&self, draft: SharedString, window: &mut Window, cx: &mut App) {
        self.field.update(cx, |field, cx| {
            field.set_value(draft.clone(), window, cx);
            let line = draft.matches('\n').count() as u32;
            field.set_cursor_position(Position::new(line, u32::MAX), window, cx);
        });
        self.store_draft(draft, window, cx);
    }

    fn store_draft(&self, draft: SharedString, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.draft = draft.clone();
            cx.notify();
        });
        if let Some(handler) = &self.on_value_change {
            handler(&draft, window, cx);
        }
    }

    fn set_files(&self, files: Vec<Attachment>, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.files = files.clone();
            cx.notify();
        });
        if let Some(handler) = &self.on_files_change {
            handler(&files, window, cx);
        }
    }

    fn set_queue(&self, queue: Vec<QueuedMessage>, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.queue = queue.clone();
            cx.notify();
        });
        if let Some(handler) = &self.on_queue_change {
            handler(&queue, window, cx);
        }
    }

    fn add_files(
        &self,
        added: impl IntoIterator<Item = Attachment>,
        narrowed: Option<&str>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.attachable || self.disabled {
            return;
        }
        let current = &self.state.read(cx).files;
        let next = merge_files(current, added, &self.accept, narrowed, self.max_files);
        if next != *current {
            self.set_files(next, window, cx);
        }
    }

    fn submit(&self, window: &mut Window, cx: &mut App) {
        let (text, files) = {
            let state = self.state.read(cx);
            (
                SharedString::from(state.draft.trim().to_string()),
                state.files.clone(),
            )
        };
        if self.disabled || (text.is_empty() && files.is_empty()) {
            return;
        }
        self.state.update(cx, |state, _| state.history_index = None);
        if self.queueable && self.status.is_some_and(InputMessageStatus::is_busy) {
            let (queue, attached) = self.state.update(cx, |state, _| {
                state.serial += 1;
                let mut queue = state.queue.clone();
                queue.push(
                    QueuedMessage::new(format!("zx-queued-{}", state.serial), text).files(files),
                );
                (queue, !state.files.is_empty())
            });
            self.set_queue(queue, window, cx);
            if attached {
                self.set_files(Vec::new(), window, cx);
            }
            self.set_draft(SharedString::default(), window, cx);
        } else if let Some(handler) = &self.on_send {
            handler(&text, &files, None, window, cx);
        }
    }

    /// 出队一条。一次只发一条:使用者在 `on_send` 里把状态置回忙,下一轮结束再发下一条。
    fn dispatch(&self, window: &mut Window, cx: &mut App) {
        let mut queue = self.state.read(cx).queue.clone();
        if queue.is_empty() {
            return;
        }
        let head = queue.remove(0);
        let left = queue.len();
        self.state.update(cx, |state, _| {
            state.announcement = if left == 0 {
                "Queued message sent.".into()
            } else {
                format!("Queued message sent. {left} left in queue.").into()
            };
        });
        self.set_queue(queue, window, cx);
        if let Some(handler) = &self.on_send {
            handler(&head.text, &head.files, Some(&head.id), window, cx);
        }
    }

    fn edit(&self, id: &str, window: &mut Window, cx: &mut App) {
        let mut queue = self.state.read(cx).queue.clone();
        let Some(index) = queue.iter().position(|item| item.id == id) else {
            return;
        };
        let item = queue.remove(index);
        self.state.update(cx, |state, _| state.history_index = None);
        self.set_queue(queue, window, cx);
        if self.attachable {
            let mut files = item.files;
            files.truncate(self.max_files.unwrap_or(files.len()));
            self.set_files(files, window, cx);
        }
        self.set_draft(item.text, window, cx);
    }

    fn remove_queued(&self, id: &str, window: &mut Window, cx: &mut App) {
        let mut queue = self.state.read(cx).queue.clone();
        let Some(index) = queue.iter().position(|item| item.id == id) else {
            return;
        };
        queue.remove(index);
        // 焦点给同下标的行,否则上一行,否则文本框。
        let neighbour = queue
            .get(index)
            .or_else(|| queue.last())
            .and_then(|item| self.state.read(cx).row_focus.get(&item.id).cloned());
        let target = neighbour.unwrap_or_else(|| self.field.focus_handle(cx));
        window.focus(&target, cx);
        self.set_queue(queue, window, cx);
    }

    fn move_queued(&self, id: &str, to: usize, window: &mut Window, cx: &mut App) {
        let mut queue = self.state.read(cx).queue.clone();
        let Some(index) = queue.iter().position(|item| item.id == id) else {
            return;
        };
        if to >= queue.len() || to == index {
            return;
        }
        let item = queue.remove(index);
        queue.insert(to, item);
        self.set_queue(queue, window, cx);
    }

    fn remove_file(&self, key: &str, window: &mut Window, cx: &mut App) {
        let mut files = self.state.read(cx).files.clone();
        let Some(index) = files.iter().position(|file| file.key() == key) else {
            return;
        };
        files.remove(index);
        let neighbour = files
            .get(index)
            .or_else(|| files.last())
            .and_then(|file| self.state.read(cx).badge_focus.get(&file.key()).cloned());
        let target = neighbour.unwrap_or_else(|| self.field.focus_handle(cx));
        window.focus(&target, cx);
        self.set_files(files, window, cx);
    }

    fn pick(&self, narrowed: Option<SharedString>, window: &mut Window, cx: &mut App) {
        if !self.attachable || self.disabled {
            return;
        }
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: self.max_files != Some(1),
            prompt: None,
        });
        let state = self.state.downgrade();
        let accept = self.accept.clone();
        let max = self.max_files;
        let handler = self.on_files_change.clone();
        window
            .spawn(cx, async move |cx| {
                // 取消、平台不支持(web)时保持原样。
                let Ok(Ok(Some(paths))) = paths.await else {
                    return;
                };
                let _ = cx.update(|window, cx| {
                    let next = state.update(cx, |state, cx| {
                        let added = paths.into_iter().filter_map(Attachment::from_path);
                        let next =
                            merge_files(&state.files, added, &accept, narrowed.as_deref(), max);
                        (next != state.files).then(|| {
                            state.files = next.clone();
                            cx.notify();
                            next
                        })
                    });
                    if let (Ok(Some(next)), Some(handler)) = (next, handler) {
                        handler(&next, window, cx);
                    }
                });
            })
            .detach();
    }

    /// `older` 为 ↑。返回是否处理了按键。
    fn recall(&self, older: bool, window: &mut Window, cx: &mut App) -> bool {
        if self.history.is_empty() {
            return false;
        }
        let field = self.field.read(cx);
        let value = field.value();
        let selection = field.selected_range();
        let index = self.state.read(cx).history_index;
        let next = if older {
            // 已在最旧一条时放行原生行为。
            if value[..selection.start].contains('\n') || index == Some(0) {
                return false;
            }
            if index.is_none() {
                self.state.update(cx, |state, _| state.stash = value.clone());
            }
            Some(index.map_or(self.history.len(), |at| at.min(self.history.len())) - 1)
        } else {
            let Some(index) = index else {
                return false;
            };
            if value[selection.end..].contains('\n') {
                return false;
            }
            (index + 1 < self.history.len()).then_some(index + 1)
        };
        let text = match next {
            Some(at) => self.history[at].clone(),
            None => self.state.read(cx).stash.clone(),
        };
        self.state.update(cx, |state, _| state.history_index = next);
        self.set_draft(text, window, cx);
        true
    }
}

// ------------------------------------------------------------------------------------------------
// 渲染

impl RenderOnce for InputMessage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| composer(self, window, cx))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SendMode {
    Send,
    Queue,
    Stop,
}

fn composer(
    props: InputMessage,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let InputMessage {
        id,
        size,
        value,
        default_value,
        placeholder,
        label,
        left,
        right,
        disabled,
        min_rows,
        max_rows,
        click_to_focus,
        send_label,
        files,
        default_files,
        accept,
        max_files,
        preview_size,
        status,
        queue,
        default_queue,
        show_queue,
        history,
        suggestion,
        suggestions,
        on_value_change,
        on_send,
        on_files_change,
        on_queue_change,
        on_stop,
    } = props;
    let zx = resolve_size(size, cx);
    let compact = zx == ZxSize::Compact;
    let attachable = on_files_change.is_some() || default_files.is_some();
    let queueable = status.is_some() && (on_queue_change.is_some() || default_queue.is_some());

    let initial = value.clone().unwrap_or_else(|| default_value.clone());
    let state = window.use_keyed_state("zx-composer", cx, |_, _| State {
        draft: initial.clone(),
        files: default_files.unwrap_or_default(),
        queue: default_queue.unwrap_or_default(),
        status,
        ..State::default()
    });
    let previous = state.update(cx, |state, _| {
        if let Some(value) = value {
            state.draft = value;
        }
        if let Some(files) = files {
            state.files = files;
        }
        if let Some(queue) = queue {
            state.queue = queue;
        }
        std::mem::replace(&mut state.status, status)
    });

    // 文本框的行数上限把上下内边距算在 `max_rows` 行里,能完整露出的少一行。
    let rows = max_rows.saturating_sub(1).max(min_rows);
    let holder = use_text::<TextareaMode>("zx-composer-field", window, cx, move |window, cx| {
        TextareaState::new(window, cx)
            .auto_grow(min_rows, rows)
            .default_value(initial)
    });
    let field = holder.read(cx).state.clone();
    let ctx = Rc::new(Ctx {
        state: state.clone(),
        field: field.clone(),
        disabled,
        status,
        queueable,
        attachable,
        accept,
        max_files,
        history,
        on_value_change,
        on_send,
        on_files_change,
        on_queue_change,
    });

    // 忙 → 不忙(且没出错),或出错 → 空闲:发队首。
    let finished = match (previous, status) {
        (Some(before), Some(after)) if queueable => {
            (before.is_busy() && !after.is_busy() && after != InputMessageStatus::Error)
                || (before == InputMessageStatus::Error
                    && matches!(after, InputMessageStatus::Idle | InputMessageStatus::Ready))
        }
        _ => false,
    };
    if finished {
        let ctx = ctx.clone();
        window.defer(cx, move |window, cx| ctx.dispatch(window, cx));
    }

    let list = Group::new("zx-composer-suggestions", window, cx);
    let (draft, attached, queued, dragging) = {
        let mut current = state.read(cx);
        if current.dragging && !cx.has_active_drag() {
            state.update(cx, |state, _| state.dragging = false);
            current = state.read(cx);
        }
        (
            current.draft.clone(),
            current.files.clone(),
            current.queue.clone(),
            current.dragging,
        )
    };
    let list_open = !suggestions.is_empty() && draft.is_empty() && !disabled;
    if !list_open && list.active(cx).is_some() {
        list.set_active(None, cx);
    }
    let ghost = suggestion
        .clone()
        .filter(|_| draft.is_empty() && !dragging);
    let placeholder: SharedString = if dragging {
        DROP_PLACEHOLDER.into()
    } else if ghost.is_some() {
        SharedString::default()
    } else {
        placeholder.unwrap_or_else(|| PLACEHOLDER.into())
    };

    let typing = ctx.clone();
    let typing_list = list.clone();
    let blur_list = list.clone();
    sync_text(
        &holder,
        TextSync {
            value: Some(draft.clone()),
            placeholder: placeholder.clone(),
            disabled,
            read_only: false,
            accessibility: InputAccessibility::new(Some(Role::MultilineTextInput))
                .with_label(Some(label))
                .with_placeholder((!placeholder.is_empty()).then_some(placeholder)),
            on_change: Some(Rc::new(move |value, window, cx| {
                // 真实输入退出历史回溯、取消高亮。
                typing
                    .state
                    .update(cx, |state, _| state.history_index = None);
                typing_list.set_active(None, cx);
                typing.store_draft(value.to_string().into(), window, cx);
            })),
            on_submit: None,
            on_blur: Some(Rc::new(move |_, _, cx| blur_list.set_active(None, cx))),
        },
        window,
        cx,
    );

    let focus = field.focus_handle(cx);
    let focused = focus.is_focused(window) && !disabled;
    let touch = window.last_input_was_touch();
    let hovered = state.read(cx).hovered && click_to_focus && !disabled && !touch;

    let colors = cx.zx().colors();
    let dark = cx.zx().is_dark();
    let shadows = colors.shadow(2);
    let (surface, accent, border, foreground) = (
        color(colors.surface(2)),
        color(colors.accent),
        color(colors.border),
        color(colors.foreground),
    );
    let radius = cx.zx().radii().container;
    let rest = shadows
        .first()
        .filter(|shadow| !shadow.inset)
        .map_or(border.opacity(0.), |shadow| color(shadow.color));
    let ring = ease(
        "zx-composer-ring",
        if dragging {
            accent
        } else if focused {
            foreground.opacity(0.2)
        } else if hovered {
            border
        } else {
            rest
        },
        Tier::Fast,
        window,
        cx,
    );
    let shadow = if ring == rest {
        box_shadows(shadows)
    } else {
        vec![
            BoxShadow {
                color: color_alpha(0x000000FF, if dark { 0.18 } else { 0.06 }),
                offset: point(px(0.), px(1.)),
                blur_radius: px(1.),
                spread_radius: px(-0.5),
                inset: false,
            },
            BoxShadow {
                color: ring,
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(1.),
                inset: false,
            },
        ]
    };

    let queue_region = (queueable && show_queue).then(|| {
        region(
            "zx-composer-queue",
            !queued.is_empty(),
            queue_rows(&ctx, &queued, zx, window, cx),
        )
    });
    let files_region = attachable.then(|| {
        region(
            "zx-composer-files",
            !attached.is_empty(),
            attachments(&ctx, &attached, preview_size, window, cx),
        )
    });
    let editor = editor(
        &ctx,
        &list,
        &suggestions,
        ghost,
        suggestion,
        list_open,
        zx,
        window,
        cx,
    );

    // 插槽里的内置部件经它拿到文件选择器。
    let attach = {
        let ctx = ctx.clone();
        AttachScope {
            pick: Rc::new(move |accept, window, cx| ctx.pick(accept, window, cx)),
            disabled: disabled || !attachable,
            compact,
        }
    };

    let busy = status.is_some_and(InputMessageStatus::is_busy);
    let ready = !disabled && (!draft.trim().is_empty() || !attached.is_empty());
    let (mode, send_disabled, send_name) = if busy && ready && queueable {
        (SendMode::Queue, false, "Queue message".into())
    } else if busy && on_stop.is_some() {
        (SendMode::Stop, disabled, "Stop".into())
    } else {
        (SendMode::Send, !ready, send_label)
    };
    let send = send_button(&ctx, mode, send_disabled, send_name, on_stop, zx, window, cx);

    let footer = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(if compact { 6. } else { 8. }))
        .debug_selector(|| "zx-composer-footer".into())
        .child(provide(
            &ATTACH,
            attach.clone(),
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_w_0()
                .children(left),
        ))
        .child(provide(
            &ATTACH,
            attach,
            div()
                .flex()
                .items_center()
                .flex_none()
                .gap(px(6.))
                .children(right)
                .child(send),
        ));

    let list_region = (!suggestions.is_empty()).then(|| {
        region(
            "zx-composer-list",
            list_open,
            suggestion_list(&ctx, &list, &suggestions, zx, window, cx),
        )
        .solid()
    });

    let announcement = state.read(cx).announcement.clone();
    let hover_state = state.clone();
    let click_field = field.downgrade();
    let drop_ctx = ctx.clone();
    let drag_state = state.clone();
    let droppable = attachable && !disabled;
    let root = div()
        .id(id)
        .test_support()
        .debug_selector(|| "zx-composer".into())
        .role(Role::Group)
        .relative()
        .flex()
        .flex_col()
        .gap(px(4.))
        .p(px(8.))
        .w_full()
        .bg(surface)
        .rounded(px(radius))
        .shadow(shadow)
        .children(queue_region)
        .children(files_region)
        .child(editor)
        .child(footer)
        .children(list_region)
        .child(
            div()
                .id("zx-composer-announce")
                .test_support()
                .role(Role::Status)
                .aria_label(announcement)
                .absolute()
                .size_0(),
        )
        .when(disabled, |root| {
            root.opacity(0.5)
                .capture_any_mouse_down(|_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
        })
        .when(!disabled && click_to_focus, |root| {
            root.cursor_text()
                .on_hover(move |over, _, cx| {
                    hover_state.update(cx, |state, cx| {
                        state.hovered = *over;
                        cx.notify();
                    })
                })
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    // 按钮、文本框、队列行自己接管了焦点时不动。
                    if !window.default_prevented() {
                        let _ = click_field.update(cx, |field, cx| field.focus(window, cx));
                        window.prevent_default();
                    }
                })
        })
        .when(droppable, |root| {
            let hover = drag_state.clone();
            root.on_drag_move::<ExternalPaths>(move |event, _, cx| {
                let over = event.bounds.contains(&event.event.position);
                hover.update(cx, |state, cx| {
                    if state.dragging != over {
                        state.dragging = over;
                        cx.notify();
                    }
                })
            })
            .on_drop(move |paths: &ExternalPaths, window, cx| {
                drag_state.update(cx, |state, cx| {
                    state.dragging = false;
                    cx.notify();
                });
                let files = paths.paths().iter().filter_map(Attachment::from_path);
                drop_ctx.add_files(files, None, window, cx);
            })
        });
    scoped(root).size(zx).surface(2)
}

#[allow(clippy::too_many_arguments)]
fn editor(
    ctx: &Rc<Ctx>,
    list: &Group,
    suggestions: &[SharedString],
    ghost: Option<SharedString>,
    suggestion: Option<SharedString>,
    list_open: bool,
    zx: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let field = &ctx.field;
    let focus = field.focus_handle(cx);
    let focused = focus.is_focused(window) && !ctx.disabled;
    let touch = window.last_input_was_touch();
    let colors = cx.zx().colors();
    let (foreground, muted) = (color(colors.foreground), color(colors.muted_foreground));
    let (pad_x, pad_y) = (8., 6.);
    let count = suggestions.len();
    let items: Rc<[SharedString]> = suggestions.into();
    let description = ghost.as_ref().map(|suggestion| {
        SharedString::from(format!(
            "Suggested prompt: {suggestion}. Press Tab to fill it in."
        ))
    });

    let enter = (ctx.clone(), list.clone(), items.clone());
    let down = (ctx.clone(), list.clone());
    let up = (ctx.clone(), list.clone());
    let escape = list.clone();
    let tab = ctx.clone();
    let frame = InputBase::new("zx-composer-input")
        .semantic_owner(field.entity_id())
        .focused(focused)
        .disabled(ctx.disabled)
        .flex()
        .w_full()
        .min_w_0()
        .px(px(pad_x))
        .py(px(pad_y))
        .zx_text(TextRole::Subtitle, zx)
        .zx_weight(Weight::Normal)
        .text_color(foreground)
        .when(touch, |frame| frame.text_size(px(TOUCH_FONT)))
        .when(ctx.disabled, |frame| frame.map(keep_unfocused))
        .when_some(description, |frame, description| {
            frame.role(Role::Group).aria_description(description)
        })
        // 按键优先级:输入法组合 → 建议列表 → Tab 填建议 → 历史 → Enter 发送。
        .capture_action(move |action: &Enter, window, cx| {
            let (ctx, list, items) = &enter;
            if ctx.field.read(cx).is_composing() {
                cx.stop_propagation();
                return;
            }
            if action.shift && !action.secondary {
                return;
            }
            cx.stop_propagation();
            match list.active(cx).filter(|_| list_open && !action.secondary) {
                Some(index) if index < items.len() => {
                    ctx.set_draft(items[index].clone(), window, cx)
                }
                _ => ctx.submit(window, cx),
            }
        })
        .capture_action(move |_: &MoveDown, window, cx| {
            let (ctx, list) = &down;
            if ctx.field.read(cx).is_composing() {
                return;
            }
            if list_open {
                let next = list.active(cx).map_or(0, |at| (at + 1).min(count - 1));
                list.set_active(Some(next), cx);
                cx.stop_propagation();
            } else if ctx.recall(false, window, cx) {
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &MoveUp, window, cx| {
            let (ctx, list) = &up;
            if ctx.field.read(cx).is_composing() {
                return;
            }
            if let Some(at) = list.active(cx).filter(|_| list_open) {
                list.set_active(at.checked_sub(1), cx);
                cx.stop_propagation();
            } else if ctx.recall(true, window, cx) {
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &Escape, _, cx| {
            if list_open && escape.active(cx).is_some() {
                escape.set_active(None, cx);
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &IndentInline, window, cx| {
            cx.stop_propagation();
            match &suggestion {
                Some(suggestion) if tab.state.read(cx).draft.is_empty() => {
                    tab.set_draft(suggestion.clone(), window, cx)
                }
                _ => window.focus_next(cx),
            }
        })
        .capture_action(|_: &OutdentInline, window, cx| {
            cx.stop_propagation();
            window.focus_prev(cx);
        })
        .child(field.clone());

    let overlay = ghost.map(|suggestion| {
        div()
            .debug_selector(|| "zx-composer-ghost".into())
            .absolute()
            .inset_0()
            .overflow_hidden()
            .px(px(pad_x))
            .py(px(pad_y))
            .zx_text(TextRole::Subtitle, zx)
            .zx_weight(Weight::Normal)
            .text_color(muted)
            .when(touch, |ghost| ghost.text_size(px(TOUCH_FONT)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().min_w_0().truncate().child(suggestion))
                    .child(
                        div()
                            .relative()
                            .top(px(-1.))
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .h(px(18.))
                            .min_w(px(18.))
                            .px(px(4.))
                            .rounded(px(2.))
                            .bg(foreground.opacity(0.08))
                            .font_family(MONO)
                            .text_size(px(11.))
                            .child("Tab"),
                    ),
            )
    });
    div()
        .relative()
        .w_full()
        .child(frame)
        .children(overlay)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn send_button(
    ctx: &Rc<Ctx>,
    mode: SendMode,
    disabled: bool,
    name: SharedString,
    on_stop: Option<StopHandler>,
    zx: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let (side, arrow) = match zx {
        ZxSize::Default => (28., 19.),
        ZxSize::Compact => (24., 15.),
    };
    let colors = cx.zx().colors();
    let (foreground, background) = (color(colors.foreground), color(colors.background));
    let radius = cx.zx().radii().control;
    let focus = window
        .use_keyed_state("zx-composer-send", cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        })
        .read(cx)
        .clone()
        .tab_stop(!disabled);
    let ring = (focus.is_focused(window) && window.last_input_was_keyboard())
        .then(|| focus_ring(cx).rounded(px(radius + 2.)));
    let ctx = ctx.clone();
    press("zx-composer-send-press", move |pressed| {
        let fill = |alpha: f32| background.blend(foreground.opacity(alpha));
        BaseButton::new("zx-composer-send-button")
            .track_focus(&focus)
            .disabled(disabled)
            .accessibility_label(name)
            .debug_selector(|| "zx-composer-send".into())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(side))
            .text_color(background)
            .when(disabled, |button| button.opacity(0.5))
            .when(!disabled, |button| button.cursor_pointer())
            .on_click(move |_, window, cx| match mode {
                SendMode::Stop => {
                    if let Some(on_stop) = &on_stop {
                        on_stop(window, cx);
                    }
                }
                SendMode::Send | SendMode::Queue => ctx.submit(window, cx),
            })
            .child(
                pressed
                    .surface()
                    .rounded(px(radius))
                    .bg(if pressed.pressed {
                        fill(0.8)
                    } else {
                        foreground
                    })
                    .when(!disabled && !pressed.pressed, |surface| {
                        surface.hover(move |surface| surface.bg(fill(0.9)))
                    }),
            )
            .child(div().relative().child(swap(
                "zx-composer-send-icon",
                mode == SendMode::Stop,
                move |&stop| {
                    let icon = if stop {
                        div()
                            .size(px(12.))
                            .rounded(px(3.))
                            .bg(background)
                            .into_any_element()
                    } else {
                        glyph(Glyph::ArrowUp).size(px(arrow)).into_any_element()
                    };
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(arrow))
                        .child(icon)
                },
            )))
            .children(ring)
    })
    .disabled(disabled)
}

fn suggestion_list(
    ctx: &Rc<Ctx>,
    list: &Group,
    suggestions: &[SharedString],
    zx: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let compact = zx == ZxSize::Compact;
    let (height, pad) = if compact { (28., 8.) } else { (32., 10.) };
    let colors = cx.zx().colors();
    let (foreground, muted, border) = (
        color(colors.foreground),
        color(colors.muted_foreground),
        color(colors.border),
    );
    let radius = px(cx.zx().radii().item);
    let active = list.active(cx);
    let rows: Vec<_> = suggestions
        .iter()
        .enumerate()
        .map(|(index, suggestion)| {
            let lit = active == Some(index);
            let tone = ease(
                ("zx-composer-option-tone", index),
                if lit { foreground } else { muted },
                Tier::Fast,
                window,
                cx,
            );
            let hint = if lit {
                Some(
                    glyph(Glyph::Custom(&["M9 10l-5 5 5 5", "M20 4v7a4 4 0 0 1-4 4H4"]))
                        .size(px(13.))
                        .into_any_element(),
                )
            } else {
                (active.is_none() && index == 0).then(|| {
                    div()
                        .text_color(muted)
                        .child(glyph(Glyph::ArrowDown).size(px(13.)))
                        .into_any_element()
                })
            };
            let ctx = ctx.clone();
            let text = suggestion.clone();
            let row = div()
                .id(("zx-composer-option", index))
                .test_support()
                .debug_selector(move || format!("zx-composer-option-{index}"))
                .role(Role::ListBoxOption)
                .aria_selected(lit)
                .aria_label(suggestion.clone())
                .flex()
                .items_center()
                .gap(px(8.))
                .h(px(height))
                .px(px(pad))
                .rounded(radius)
                .cursor_pointer()
                .text_color(tone)
                // 点行时焦点留在文本框。
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(move |_, window, cx| {
                    ctx.set_draft(text.clone(), window, cx);
                    let focus = ctx.field.focus_handle(cx);
                    window.focus(&focus, cx);
                })
                .child(div().flex_1().min_w_0().truncate().child(suggestion.clone()))
                .child(div().flex_none().size(px(13.)).children(hint));
            list.item(index, row)
        })
        .collect();
    div()
        .mx(px(-8.))
        .mt(px(-4.))
        .child(
            div()
                .id("zx-composer-listbox")
                .role(Role::ListBox)
                .aria_label("Suggested prompts")
                .mt(px(8.))
                .pt(px(6.))
                .px(px(6.))
                .border_t_1()
                .border_color(border.opacity(0.6))
                .zx_text(TextRole::Subtitle, zx)
                .zx_weight(Weight::Normal)
                .child(
                    list.container()
                        .highlight(Highlight::new().radius(radius))
                        .flex()
                        .flex_col()
                        .children(rows),
                ),
        )
        .into_any_element()
}

fn attachments(
    ctx: &Rc<Ctx>,
    files: &[Attachment],
    size: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (entries, layout) = ctx.state.update(cx, |state, cx| {
        keep_exiting(
            &mut state.shown_files,
            files.iter().map(|file| (file.key(), file.clone())),
        );
        for file in files {
            state
                .badge_focus
                .entry(file.key())
                .or_insert_with(|| cx.focus_handle().tab_stop(true));
        }
        (
            state
                .shown_files
                .iter()
                .map(|entry| (entry.key.clone(), entry.item.clone(), entry.leaving))
                .collect::<Vec<_>>(),
            state.layouts[0].clone(),
        )
    });
    let touch = window.last_input_was_touch();
    let order: Vec<SharedString> = files.iter().map(Attachment::key).collect();
    let radius = px((cx.zx().radii().container - 8.0).max(0.0));
    let tiles: Vec<_> = entries
        .into_iter()
        .map(|(key, file, leaving)| {
            let (focus, hovered) = {
                let state = ctx.state.read(cx);
                (
                    state.badge_focus.get(&key).cloned(),
                    state.hovered_file.as_ref() == Some(&key),
                )
            };
            let focused = focus
                .as_ref()
                .is_some_and(|focus| focus.is_focused(window) && window.last_input_was_keyboard());
            let shown = ease(
                SharedString::from(format!("zx-composer-badge-{key}")),
                if touch || hovered || focused {
                    1.0_f32
                } else {
                    0.0
                },
                Tier::Fast,
                window,
                cx,
            );
            let badge = focus.filter(|_| !leaving).map(|focus| {
                let remove = ctx.clone();
                let remove_key = key.clone();
                let name: SharedString = format!("Remove {}", file.name()).into();
                let selector = format!("zx-composer-remove-{}", file.name());
                let button = BaseButton::new(SharedString::from(format!("zx-remove-{key}")))
                    .track_focus(&focus)
                    .accessibility_label(name)
                    .debug_selector(move || selector)
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(20.))
                    .rounded_full()
                    .bg(color_alpha(0x000000FF, 0.9))
                    .text_color(color(0xFFFFFFFF))
                    .cursor_pointer()
                    .opacity(shown)
                    .when(focused, |button| {
                        button
                            .border_1()
                            .border_color(color(cx.zx().colors().focus_ring))
                    })
                    .on_click(move |_, window, cx| remove.remove_file(&remove_key, window, cx))
                    .child(glyph(Glyph::Close).stroke_width(2.).size(px(12.)));
                div().absolute().top(px(4.)).right(px(4.)).child(
                    Tooltip::new(SharedString::from(format!("zx-remove-tip-{key}")))
                        .content("Remove")
                        .child(button),
                )
            });
            let hover = ctx.state.clone();
            let hover_key = key.clone();
            let tile = div()
                .id(SharedString::from(format!("zx-composer-file-{key}")))
                .relative()
                .flex_none()
                .cursor(CursorStyle::Arrow)
                .on_hover(move |over, window, cx| {
                    let over = *over && !window.last_input_was_touch();
                    hover.update(cx, |state, cx| {
                        let next = if over {
                            Some(hover_key.clone())
                        } else {
                            state.hovered_file.clone().filter(|key| *key != hover_key)
                        };
                        if state.hovered_file != next {
                            state.hovered_file = next;
                            cx.notify();
                        }
                    })
                })
                .child(
                    FileThumbnail::new("zx-composer-thumb", file)
                        .size(size)
                        .radius(radius),
                )
                .children(badge);
            let state = ctx.state.clone();
            let gone = key.clone();
            layout_item(&layout, key, tile)
                .leaving(leaving)
                .on_left(move |_, cx| {
                    state.update(cx, |state, cx| {
                        state.shown_files.retain(|entry| entry.key != gone);
                        state.badge_focus.remove(&gone);
                        cx.notify();
                    })
                })
        })
        .collect();
    TooltipGroup::new("zx-composer-file-tips")
        .w_full()
        .child(layout_group(
            &layout,
            &order,
            div()
                .relative()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .pb(px(4.))
                .children(tiles),
        ))
        .into_any_element()
}

fn queue_rows(
    ctx: &Rc<Ctx>,
    queue: &[QueuedMessage],
    zx: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (entries, layout) = ctx.state.update(cx, |state, cx| {
        keep_exiting(
            &mut state.shown_rows,
            queue.iter().map(|item| (item.id.clone(), item.clone())),
        );
        for item in queue {
            state
                .row_focus
                .entry(item.id.clone())
                .or_insert_with(|| cx.focus_handle().tab_stop(true));
        }
        (
            state
                .shown_rows
                .iter()
                .map(|entry| (entry.key.clone(), entry.item.clone(), entry.leaving))
                .collect::<Vec<_>>(),
            state.layouts[1].clone(),
        )
    });
    let compact = zx == ZxSize::Compact;
    let (height, pad) = if compact { (28., 8.) } else { (32., 10.) };
    let colors = cx.zx().colors();
    let (fill, foreground, muted, hover_fill) = (
        color(colors.muted),
        color(colors.foreground),
        color(colors.muted_foreground),
        color(colors.hover),
    );
    let touch = window.last_input_was_touch();
    let order: Vec<SharedString> = queue.iter().map(|item| item.id.clone()).collect();
    let count = queue.len();
    let list_bounds = window.use_keyed_state("zx-composer-queue-bounds", cx, |_, _| {
        Rc::new(std::cell::Cell::new(gpui_kit::Bounds::<Pixels>::default()))
    });
    let list_bounds = list_bounds.read(cx).clone();
    let pitch = height + 4.0;
    let mut index = 0usize;
    let rows: Vec<_> = entries
        .into_iter()
        .map(|(key, item, leaving)| {
            let position = index;
            if !leaving {
                index += 1;
            }
            let (focus, hovered, held) = {
                let state = ctx.state.read(cx);
                (
                    state.row_focus.get(&key).cloned(),
                    state.hovered_row.as_ref() == Some(&key),
                    state
                        .drag
                        .as_ref()
                        .filter(|drag| drag.active && drag.id == key)
                        .map(|drag| drag.grab),
                )
            };
            let focus = focus.filter(|_| !leaving);
            let keyboard = window.last_input_was_keyboard();
            let ringed = keyboard && focus.as_ref().is_some_and(|f| f.is_focused(window));
            let within = keyboard
                && focus
                    .as_ref()
                    .is_some_and(|f| f.contains_focused(window, cx));
            let shown = ease(
                SharedString::from(format!("zx-composer-row-remove-{key}")),
                if touch || hovered || within {
                    1.0_f32
                } else {
                    0.0
                },
                Tier::Fast,
                window,
                cx,
            );
            let text = item.label();
            let remove = ctx.clone();
            let remove_key = key.clone();
            let remove_button = BaseButton::new(SharedString::from(format!("zx-unqueue-{key}")))
                .accessibility_label(format!("Remove queued message: {text}"))
                .debug_selector(move || format!("zx-composer-unqueue-{position}"))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(20.))
                .rounded_full()
                .text_color(muted)
                .cursor_pointer()
                .opacity(shown)
                .hover(move |button| button.bg(hover_fill).text_color(foreground))
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    remove.remove_queued(&remove_key, window, cx);
                })
                .child(glyph(Glyph::Close).stroke_width(2.).size(px(13.)));
            let files = item.files.len();
            let has_text = !item.text.is_empty();
            let hover = ctx.state.clone();
            let hover_key = key.clone();
            let double = ctx.clone();
            let double_key = key.clone();
            let keys = ctx.clone();
            let keys_key = key.clone();
            let row = div()
                .id(SharedString::from(format!("zx-composer-row-{key}")))
                .test_support()
                .debug_selector(move || format!("zx-composer-row-{position}"))
                .role(Role::Group)
                .aria_label(format!(
                    "Queued message {} of {count}: {text}",
                    position + 1
                ))
                .when_some(focus.as_ref(), |row, focus| row.track_focus(focus))
                .relative()
                .flex()
                .items_center()
                .gap(px(8.))
                .w_full()
                .h(px(height))
                .px(px(pad))
                .rounded(px(8.))
                .bg(fill)
                .cursor(if held.is_some() {
                    CursorStyle::ClosedHand
                } else {
                    CursorStyle::OpenHand
                })
                .zx_text(TextRole::Body, zx)
                .zx_weight(Weight::Normal)
                .text_color(foreground)
                .when(files > 0, |row| {
                    row.child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(px(2.))
                            .text_color(muted)
                            .child(glyph(Glyph::Image).size(px(13.)))
                            .when(has_text, |mark| mark.child(files.to_string())),
                    )
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(text.clone()),
                )
                .child(
                    div()
                        .flex_none()
                        // 按钮上按下不启动拖动、不触发编辑。
                        .on_mouse_down(MouseButton::Left, |_, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                        })
                        .child(remove_button),
                )
                .children(ringed.then(|| {
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(color(cx.zx().colors().focus_ring))
                }))
                .on_hover(move |over, window, cx| {
                    let over = *over && !window.last_input_was_touch();
                    hover.update(cx, |state, cx| {
                        let next = if over {
                            Some(hover_key.clone())
                        } else {
                            state.hovered_row.clone().filter(|key| *key != hover_key)
                        };
                        if state.hovered_row != next {
                            state.hovered_row = next;
                            cx.notify();
                        }
                    })
                })
                .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, cx| {
                    if event.click_count == 2 {
                        window.prevent_default();
                        double.edit(&double_key, window, cx);
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let modifiers = event.keystroke.modifiers;
                    match event.keystroke.key.as_str() {
                        "enter" | "f2" if !modifiers.modified() => {
                            keys.edit(&keys_key, window, cx)
                        }
                        "delete" | "backspace" if !modifiers.modified() => {
                            keys.remove_queued(&keys_key, window, cx)
                        }
                        "up" if modifiers.alt => {
                            if let Some(to) = position.checked_sub(1) {
                                keys.move_queued(&keys_key, to, window, cx);
                            }
                        }
                        "down" if modifiers.alt => {
                            keys.move_queued(&keys_key, position + 1, window, cx)
                        }
                        _ => return,
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                });

            // 1:1 跟手:画在指针下,布局位置照常重排。
            let pointer_y = window.mouse_position().y;
            let slot = list_bounds.get().top() + px(position as f32 * pitch);
            let offset = held.map_or(px(0.), |grab| pointer_y - px(grab) - slot);
            let drag = ctx.clone();
            let drag_key = key.clone();
            let bounds = list_bounds.clone();
            let body = pointer_area(
                child_id(&ElementId::from("zx-composer-row-drag"), key.clone()),
                translate(row, point(px(0.), offset)),
                move |pointer, window, cx| {
                    let y = f32::from(pointer.position.y);
                    match pointer.phase {
                        PointerPhase::Down => drag.state.update(cx, |state, cx| {
                            state.drag = Some(RowDrag {
                                id: drag_key.clone(),
                                start: y,
                                grab: y - f32::from(pointer.bounds.top()),
                                active: false,
                            });
                            cx.notify();
                        }),
                        PointerPhase::Move => {
                            let active = drag.state.update(cx, |state, cx| {
                                let Some(held) = &mut state.drag else {
                                    return false;
                                };
                                held.active |= (y - held.start).abs() > 4.0;
                                if held.active {
                                    cx.notify();
                                }
                                held.active
                            });
                            if active && count > 0 {
                                let top = f32::from(bounds.get().top());
                                let to = ((y - top) / pitch).floor().clamp(0.0, count as f32 - 1.0);
                                drag.move_queued(&drag_key, to as usize, window, cx);
                            }
                        }
                        PointerPhase::Up | PointerPhase::Cancel => {
                            drag.state.update(cx, |state, cx| {
                                state.drag = None;
                                cx.notify();
                            })
                        }
                        PointerPhase::Hover | PointerPhase::Leave => {}
                    }
                },
                window,
                cx,
            );
            let state = ctx.state.clone();
            let gone = key.clone();
            layout_item(&layout, key, div().w_full().flex_none().child(body))
                .held(held.is_some())
                .leaving(leaving)
                .on_left(move |_, cx| {
                    state.update(cx, |state, cx| {
                        state.shown_rows.retain(|entry| entry.key != gone);
                        state.row_focus.remove(&gone);
                        cx.notify();
                    })
                })
        })
        .collect();
    layout_group(
        &layout,
        &order,
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(4.))
            .pb(px(4.))
            .child(measure(list_bounds))
            .children(rows),
    )
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(files: &[Attachment]) -> Vec<&str> {
        files.iter().map(|file| file.name().as_ref()).collect()
    }

    #[test]
    fn input_message_accept_dedupe_and_limit() {
        let file = |name: &str, mime: &str| Attachment::new(name.to_string(), mime.to_string(), vec![1]);
        let png = file("a.PNG", "image/png");
        let pdf = file("b.pdf", "application/pdf");
        let txt = file("c.txt", "text/plain");
        let all = [png.clone(), pdf.clone(), txt.clone(), png.clone()];
        assert_eq!(names(&merge_files(&[], all.clone(), ACCEPT, None, None)), ["a.PNG", "b.pdf"]);
        assert_eq!(names(&merge_files(&[], all.clone(), "image/*,.TXT", None, None)), ["a.PNG", "c.txt"]);
        assert_eq!(names(&merge_files(&[], all.clone(), "", None, Some(2))), ["a.PNG", "b.pdf"]);
        assert_eq!(names(&merge_files(&[pdf], all, "*/*", Some("image/*"), None)), ["b.pdf", "a.PNG"]);
    }
}
