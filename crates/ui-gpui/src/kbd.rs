//! `Kbd` / `KbdGroup`:全库唯一的键帽样式,以及读同一种快捷键写法的监听。
//! 手感记录见 `components/kbd/craft.md`。

use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::{
    App, Context, ElementId, FocusHandle, InteractiveElement as _, IntoElement, Keystroke,
    KeystrokeEvent, OperatingSystem, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, px,
};

use crate::primitives::{MONO, SANS, TextExt as _, Weight};
use crate::theme::{ActiveZx as _, color, color_alpha};
use crate::tokens::Sizes;

/// 键帽色调。`Inverted` 用在深色表面:tooltip、toast、`primary` 按钮。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KbdTone {
    #[default]
    Default,
    Inverted,
}

/// 一个键帽。
#[derive(IntoElement)]
pub struct Kbd {
    key: SharedString,
    tone: KbdTone,
    aria_hidden: bool,
    /// 组内序号,同一组里重复的键靠它区分。
    index: usize,
}

impl Kbd {
    pub fn new(key: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            tone: KbdTone::Default,
            aria_hidden: false,
            index: 0,
        }
    }

    pub fn tone(mut self, tone: KbdTone) -> Self {
        self.tone = tone;
        self
    }

    /// 键帽只是某个控件上的提示时设为 `true`,读屏不单独读它。
    pub fn aria_hidden(mut self, hidden: bool) -> Self {
        self.aria_hidden = hidden;
        self
    }
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.zx();
        let colors = theme.colors();
        let (background, foreground) = match self.tone {
            KbdTone::Default => (
                color_alpha(colors.foreground, 0.08),
                color(colors.muted_foreground),
            ),
            KbdTone::Inverted => (
                color_alpha(colors.background, 0.15),
                color(colors.background),
            ),
        };
        // 等宽字体里的 ⌘ 和箭头比字母小,纯符号换无衬线。
        let family = if self.key.chars().any(|c| c.is_ascii_alphanumeric()) {
            MONO
        } else {
            SANS
        };
        // 键帽在 compact 区域里不缩小,所以固定用 default 档的 micro 字号。
        let font_size = px(Sizes::DEFAULT.micro.size);
        let selector = self.key.clone();
        let cap = div()
            .debug_selector(move || format!("zx-kbd-{selector}"))
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .h(px(18.))
            .min_w(px(18.))
            .px(px(4.))
            .rounded(px(theme.radii().key))
            .bg(background)
            .text_color(foreground)
            .font_family(family)
            .text_size(font_size)
            .line_height(font_size)
            .zx_weight(Weight::Normal)
            .whitespace_nowrap()
            .child(self.key.clone());
        if self.aria_hidden {
            return cap.into_any_element();
        }
        let id = match self.index {
            0 => ElementId::Name(self.key.clone()),
            index => ElementId::NamedInteger(self.key.clone(), index as u64),
        };
        cap.id(id)
            .role(Role::Label)
            .aria_label(self.key)
            .test_support()
            .into_any_element()
    }
}

/// [`KbdGroup`] 的内容。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KbdKeys {
    /// `"mod+shift+p"` 这样的写法,按平台换算。
    Shortcut(SharedString),
    /// 每项一个键帽,原样显示。
    Caps(Vec<SharedString>),
}

impl From<&'static str> for KbdKeys {
    fn from(shortcut: &'static str) -> Self {
        Self::Shortcut(shortcut.into())
    }
}

impl From<String> for KbdKeys {
    fn from(shortcut: String) -> Self {
        Self::Shortcut(shortcut.into())
    }
}

impl From<SharedString> for KbdKeys {
    fn from(shortcut: SharedString) -> Self {
        Self::Shortcut(shortcut)
    }
}

impl<T: Into<SharedString>> From<Vec<T>> for KbdKeys {
    fn from(caps: Vec<T>) -> Self {
        Self::Caps(caps.into_iter().map(Into::into).collect())
    }
}

impl<const N: usize> From<[&'static str; N]> for KbdKeys {
    fn from(caps: [&'static str; N]) -> Self {
        Self::Caps(caps.into_iter().map(Into::into).collect())
    }
}

/// 一组键帽,间距 2px,顺序不随 RTL 镜像。
#[derive(IntoElement)]
pub struct KbdGroup {
    keys: KbdKeys,
    tone: KbdTone,
    aria_hidden: bool,
}

impl KbdGroup {
    pub fn new(keys: impl Into<KbdKeys>) -> Self {
        Self {
            keys: keys.into(),
            tone: KbdTone::Default,
            aria_hidden: false,
        }
    }

    pub fn tone(mut self, tone: KbdTone) -> Self {
        self.tone = tone;
        self
    }

    /// 同 [`Kbd::aria_hidden`]。
    pub fn aria_hidden(mut self, hidden: bool) -> Self {
        self.aria_hidden = hidden;
        self
    }
}

impl RenderOnce for KbdGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (name, caps) = match self.keys {
            KbdKeys::Shortcut(shortcut) => {
                let caps = shortcut_caps(&shortcut, is_mac_platform(cx));
                (shortcut, caps)
            }
            KbdKeys::Caps(mut caps) => {
                caps.retain(|cap| !cap.is_empty());
                (caps.first().cloned().unwrap_or_default(), caps)
            }
        };
        let (tone, aria_hidden) = (self.tone, self.aria_hidden);
        div()
            .id(ElementId::NamedChild(
                Arc::new(ElementId::Name(name)),
                "zx-kbd-group".into(),
            ))
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(2.))
            .children(caps.into_iter().enumerate().map(|(index, key)| Kbd {
                key,
                tone,
                aria_hidden,
                index,
            }))
    }
}

/// 当前是否按 Mac 画键帽。
pub fn is_mac_platform(cx: &App) -> bool {
    matches!(
        cx.platform_info().os,
        OperatingSystem::Mac | OperatingSystem::Ios
    )
}

const PREDRAWN_SYMBOLS: &str = "⌘⌃⌥⇧↵⌫⌦⇥↑↓←→";

/// 按 `+` 分段;末尾的 `+` 是主键本身(`mod++`)。
fn segments(shortcut: &str) -> Vec<&str> {
    let mut text = shortcut.trim();
    let mut plus = false;
    if let Some(rest) = text.strip_suffix('+') {
        plus = true;
        let rest = rest.trim_end();
        text = rest.strip_suffix('+').unwrap_or(rest);
    }
    let mut parts: Vec<&str> = text
        .split('+')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    if plus {
        parts.push("+");
    }
    parts
}

#[derive(Clone, Copy)]
enum Modifier {
    Mod,
    Meta,
    Ctrl,
    Alt,
    Shift,
}

fn modifier(lower: &str) -> Option<Modifier> {
    Some(match lower {
        "mod" => Modifier::Mod,
        "cmd" | "command" | "meta" | "win" | "super" => Modifier::Meta,
        "ctrl" | "control" => Modifier::Ctrl,
        "alt" | "option" | "opt" => Modifier::Alt,
        "shift" => Modifier::Shift,
        _ => return None,
    })
}

/// 别名换成 gpui 的键名。
fn key_name(lower: &str) -> &str {
    match lower {
        "esc" => "escape",
        "return" => "enter",
        " " | "spacebar" => "space",
        "arrowup" => "up",
        "arrowdown" => "down",
        "arrowleft" => "left",
        "arrowright" => "right",
        "del" => "delete",
        "plus" => "+",
        other => other,
    }
}

/// 有固定画法的键:(Mac, 其他)。
fn cap_label(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "mod" => ("⌘", "Ctrl"),
        "meta" => ("⌘", "Win"),
        "ctrl" => ("⌃", "Ctrl"),
        "alt" => ("⌥", "Alt"),
        "shift" => ("⇧", "Shift"),
        "enter" => ("↵", "Enter"),
        "escape" => ("Esc", "Esc"),
        "backspace" => ("⌫", "Backspace"),
        "delete" => ("⌦", "Del"),
        "tab" => ("⇥", "Tab"),
        "space" => ("Space", "Space"),
        "up" => ("↑", "↑"),
        "down" => ("↓", "↓"),
        "left" => ("←", "←"),
        "right" => ("→", "→"),
        _ => return None,
    })
}

/// `KbdGroup` 对字符串写法画出的键帽,顺序同书写顺序。
pub fn shortcut_caps(shortcut: &str, mac: bool) -> Vec<SharedString> {
    let mut caps = Vec::new();
    for segment in segments(shortcut) {
        // 已经画好的写法(`⌘K`):按字符拆开、原样显示。
        let symbols = segment
            .strip_suffix(|c: char| c.is_ascii_alphanumeric())
            .unwrap_or(segment);
        if !symbols.is_empty() && symbols.chars().all(|c| PREDRAWN_SYMBOLS.contains(c)) {
            caps.extend(segment.chars().map(|c| SharedString::from(c.to_string())));
            continue;
        }
        let lower = segment.to_lowercase();
        let name = match modifier(&lower) {
            Some(Modifier::Mod) => "mod",
            Some(Modifier::Meta) => "meta",
            Some(Modifier::Ctrl) => "ctrl",
            Some(Modifier::Alt) => "alt",
            Some(Modifier::Shift) => "shift",
            None => key_name(&lower),
        };
        if let Some((apple, other)) = cap_label(name) {
            caps.push(SharedString::new_static(if mac { apple } else { other }));
            continue;
        }
        let mut chars = name.chars();
        let Some(first) = chars.next() else {
            continue;
        };
        let mut cap: String = first.to_uppercase().collect();
        cap.push_str(chars.as_str());
        caps.push(cap.into());
    }
    caps
}

/// 画出的键帽换成 `aria-keyshortcuts` 的写法:`["⌘", "↵"]` → `Meta+Enter`。
pub fn aria_key_shortcuts<S: AsRef<str>>(caps: &[S]) -> String {
    let mut result = String::new();
    for cap in caps {
        let cap = cap.as_ref();
        if cap.is_empty() {
            continue;
        }
        let name = match cap.to_lowercase().as_str() {
            "⌘" | "cmd" | "win" => "Meta",
            "⇧" => "Shift",
            "⌥" | "option" => "Alt",
            "⌃" | "ctrl" => "Control",
            "↵" | "⏎" | "return" => "Enter",
            "⌫" => "Backspace",
            "⌦" | "del" => "Delete",
            "⇥" => "Tab",
            "⎋" | "esc" => "Escape",
            "↑" => "ArrowUp",
            "↓" => "ArrowDown",
            "←" => "ArrowLeft",
            "→" => "ArrowRight",
            "␣" => "Space",
            // `+` 在这种写法里是连接符。
            "+" => "Plus",
            _ => cap,
        };
        if !result.is_empty() {
            result.push('+');
        }
        result.push_str(name);
    }
    result
}

/// 解析后的组合键。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shortcut {
    /// 匹配时 meta 或 ctrl 任一即可。
    pub primary: bool,
    pub meta: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// gpui 的键名,小写。
    pub key: String,
}

impl Shortcut {
    /// 写法同 `KbdGroup`;没有主键时返回 `None`。
    pub fn parse(shortcut: &str) -> Option<Self> {
        let mut parsed = Self::default();
        for segment in segments(shortcut) {
            let lower = segment.to_lowercase();
            match modifier(&lower) {
                Some(Modifier::Mod) => parsed.primary = true,
                Some(Modifier::Meta) => parsed.meta = true,
                Some(Modifier::Ctrl) => parsed.ctrl = true,
                Some(Modifier::Alt) => parsed.alt = true,
                Some(Modifier::Shift) => parsed.shift = true,
                None => parsed.key = key_name(&lower).to_owned(),
            }
        }
        (!parsed.key.is_empty()).then_some(parsed)
    }

    /// 非拉丁布局与 ⌥ 组合由平台处理:`Keystroke::key` 给的是键帽上的拉丁字符。
    pub fn matches(&self, keystroke: &Keystroke) -> bool {
        let held = keystroke.modifiers;
        let command = if self.primary {
            held.platform || held.control
        } else {
            held.platform == self.meta && held.control == self.ctrl
        };
        // 大写字母和上档符号本身带 Shift,所以只在声明了 `shift` 时要求。
        keystroke.key.eq_ignore_ascii_case(&self.key)
            && command
            && held.alt == self.alt
            && (!self.shift || held.shift)
    }

    fn has_modifier(&self) -> bool {
        self.primary || self.meta || self.ctrl || self.alt
    }
}

/// 加在某个区域上(`div().key_context(KEYBOARD_SCOPE)`):焦点在里面时,
/// 没指定 `scope` 的 [`KeyboardShortcut`] 不响应。
pub const KEYBOARD_SCOPE: &str = "ZxKeyboardScope";

type Handler = Rc<dyn Fn(&Keystroke, &mut Window, &mut App)>;

/// 监听一个快捷键,不画任何东西。每帧在渲染里调用 [`Self::listen`],不再调用就停止监听。
#[must_use]
pub struct KeyboardShortcut {
    id: ElementId,
    shortcut: SharedString,
    enabled: bool,
    scope: Option<FocusHandle>,
}

impl KeyboardShortcut {
    /// `shortcut` 为空时不监听。
    pub fn new(id: impl Into<ElementId>, shortcut: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            shortcut: shortcut.into(),
            enabled: true,
            scope: None,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 只在焦点位于这个句柄的元素内时响应。不设则整个窗口响应。
    pub fn scope(mut self, scope: &FocusHandle) -> Self {
        self.scope = Some(scope.clone());
        self
    }

    pub fn listen(
        self,
        handler: impl Fn(&Keystroke, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        let state = window.use_keyed_state(self.id, cx, |window, cx| {
            let owner = window.window_handle();
            Listener {
                source: SharedString::default(),
                shortcut: None,
                enabled: false,
                scope: None,
                handler: Rc::new(|_, _, _| {}),
                _subscription: cx.observe_keystrokes(
                    move |this: &mut Listener, event, window, cx| {
                        if window.window_handle() == owner {
                            this.keystroke(event, window, cx);
                        }
                    },
                ),
            }
        });
        state.update(cx, |listener, _| {
            if listener.source != self.shortcut {
                listener.shortcut = Shortcut::parse(&self.shortcut);
                listener.source = self.shortcut;
            }
            listener.enabled = self.enabled;
            listener.scope = self.scope;
            listener.handler = Rc::new(handler);
        });
    }
}

struct Listener {
    source: SharedString,
    shortcut: Option<Shortcut>,
    enabled: bool,
    scope: Option<FocusHandle>,
    handler: Handler,
    _subscription: Subscription,
}

impl Listener {
    fn keystroke(&mut self, event: &KeystrokeEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shortcut) = self.shortcut.as_ref().filter(|_| self.enabled) else {
            return;
        };
        // 被动作或别的监听处理过的键不再响应。
        if event.action.is_some()
            || window.default_prevented()
            || !shortcut.matches(&event.keystroke)
        {
            return;
        }
        let context = |name| event.context_stack.iter().any(|c| c.contains(name));
        // 不带修饰键的键在输入框里是打字。
        if !shortcut.has_modifier() && context("Input") {
            return;
        }
        let inside = match &self.scope {
            Some(scope) => scope.contains_focused(window, cx),
            None => !context(KEYBOARD_SCOPE),
        };
        if !inside {
            return;
        }
        window.prevent_default();
        // web 上停止传播才会拦下浏览器的默认行为。
        cx.stop_propagation();
        (self.handler)(&event.keystroke, window, cx);
    }
}
