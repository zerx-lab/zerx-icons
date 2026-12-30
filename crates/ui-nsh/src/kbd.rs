//! 键帽、组合键与快捷键监听。手感记录见 `components/kbd/craft.md`。
//!
//! 快捷键写法与 Web 版相同:`+` 连接,修饰键在前,一个主键在后(`mod+shift+p`、`/`、`mod++`)。
//! 监听走 NSH 的 keymap:按键匹配(含非拉丁布局)与输入框里的取舍由它决定。

use std::rc::Rc;

use nsh_core::element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes};
use nsh_core::keymap::{self, Keystroke, When};
use nsh_core::platform::Os;
use nsh_core::prelude::*;

use crate::theme::{color, palette, radius};
use crate::tokens::FontWeight as Weight;
use crate::typography::{MONO, SANS};

#[cfg(test)]
mod tests;

/// 键帽高度与最小宽度;compact 区域里也不缩小。
const CAP: f32 = 18.0;
const CAP_PADDING: f32 = 4.0;
const CAP_TEXT: f32 = 11.0;
/// 键帽之间的间距。
const CAP_GAP: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum KbdTone {
    /// 普通表面。
    #[default]
    Default,
    /// 深色表面:tooltip、toast、`primary` 按钮。
    Inverted,
}

/// 组合键(TSX:`string | string[]`)。字符串按快捷键写法解读;数组每项一个键帽,原样显示。
#[derive(Debug, Clone, PartialEq)]
pub enum Keys {
    Text(SharedString),
    Caps(Vec<SharedString>),
}

impl Default for Keys {
    fn default() -> Self {
        Keys::Text(SharedString::default())
    }
}

impl From<&'static str> for Keys {
    fn from(text: &'static str) -> Self {
        Keys::Text(text.into())
    }
}

impl From<String> for Keys {
    fn from(text: String) -> Self {
        Keys::Text(text.into())
    }
}

impl From<SharedString> for Keys {
    fn from(text: SharedString) -> Self {
        Keys::Text(text)
    }
}

impl From<Vec<SharedString>> for Keys {
    fn from(caps: Vec<SharedString>) -> Self {
        Keys::Caps(caps)
    }
}

impl<const N: usize> From<[&'static str; N]> for Keys {
    fn from(caps: [&'static str; N]) -> Self {
        Keys::Caps(caps.into_iter().map(SharedString::from).collect())
    }
}

impl JsValue for Keys {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string | string[]".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.as_string() {
            Some(text) => Ok(Keys::Text(text.into())),
            None => Vec::<SharedString>::from_js(value).map(Keys::Caps),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Keys::Text(text) => text.to_js(host),
            Keys::Caps(caps) => caps.to_js(host),
        }
    }
}

/// 单独画成键帽的符号。
const SYMBOLS: &str = "⌘⌃⌥⇧↵⌫⌦⇥↑↓←→⎋⏎␣";

/// 按字符拆键,不做平台换算(Button 的 `shortcut`):`"⌘↵"` → `⌘` `↵`,`"Ctrl+K"` → `Ctrl` `K`。
/// 数组原样使用,空串丢掉。
pub fn split_keys(keys: &Keys) -> Vec<SharedString> {
    let text = match keys {
        Keys::Caps(caps) => return non_empty(caps),
        Keys::Text(text) => text.as_str(),
    };
    let mut caps = Vec::new();
    let mut word = String::new();
    let flush = |word: &mut String, caps: &mut Vec<SharedString>| {
        if !word.is_empty() {
            caps.push(std::mem::take(word).into());
        }
    };
    let mut chars = text.trim_end().chars().peekable();
    while let Some(c) = chars.next() {
        if SYMBOLS.contains(c) {
            flush(&mut word, &mut caps);
            caps.push(c.to_string().into());
        } else if c == '+' || c.is_whitespace() {
            flush(&mut word, &mut caps);
            // 末尾的 `+` 是主键本身
            if c == '+' && chars.peek().is_none() {
                caps.push("+".into());
            }
        } else {
            word.push(c);
        }
    }
    flush(&mut word, &mut caps);
    caps
}

fn non_empty(caps: &[SharedString]) -> Vec<SharedString> {
    caps.iter().filter(|cap| !cap.is_empty()).cloned().collect()
}

/// 按 `+` 分段;末尾的 `+` 是主键本身(`mod++`)。
fn segments(shortcut: &str) -> impl Iterator<Item = &str> {
    let mut text = shortcut.trim();
    let plus = text.ends_with('+');
    if plus {
        text = text[..text.len() - 1].trim_end();
        text = text.strip_suffix('+').unwrap_or(text);
    }
    text.split('+')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .chain(plus.then_some("+"))
}

#[derive(Clone, Copy, PartialEq)]
enum Modifier {
    Mod,
    Meta,
    Ctrl,
    Alt,
    Shift,
}

fn modifier(name: &str) -> Option<Modifier> {
    Some(match name {
        "mod" => Modifier::Mod,
        "cmd" | "command" | "meta" | "win" | "super" => Modifier::Meta,
        "ctrl" | "control" => Modifier::Ctrl,
        "alt" | "option" | "opt" => Modifier::Alt,
        "shift" => Modifier::Shift,
        _ => return None,
    })
}

/// 键名别名,结果是小写的键名。
fn key_name(name: &str) -> &str {
    match name {
        "esc" => "escape",
        "return" => "enter",
        "space" | "spacebar" => " ",
        "up" => "arrowup",
        "down" => "arrowdown",
        "left" => "arrowleft",
        "right" => "arrowright",
        "del" => "delete",
        "plus" => "+",
        other => other,
    }
}

/// 有平台差异或需要换字符的键:(Mac, 其他)。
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
        " " => ("Space", "Space"),
        "arrowup" => ("↑", "↑"),
        "arrowdown" => ("↓", "↓"),
        "arrowleft" => ("←", "←"),
        "arrowright" => ("→", "→"),
        _ => return None,
    })
}

/// 已经画好的写法(`⌘K`):按字符拆开、原样显示。
fn predrawn(segment: &str) -> bool {
    let symbols = segment
        .strip_suffix(|c: char| c.is_ascii_alphanumeric())
        .unwrap_or(segment);
    !symbols.is_empty() && symbols.chars().all(|c| "⌘⌃⌥⇧↵⌫⌦⇥↑↓←→".contains(c))
}

/// [`KbdGroup`] 要画的键帽。
pub fn group_caps(keys: &Keys, mac: bool) -> Vec<SharedString> {
    let text = match keys {
        Keys::Caps(caps) => return non_empty(caps),
        Keys::Text(text) => text.as_str(),
    };
    let mut caps = Vec::new();
    for segment in segments(text) {
        if predrawn(segment) {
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
        let cap: SharedString = match cap_label(name) {
            Some((on_mac, other)) => if mac { on_mac } else { other }.into(),
            None => {
                let mut chars = name.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                    .unwrap_or_default()
                    .into()
            }
        };
        caps.push(cap);
    }
    caps
}

/// 把快捷键写法换成 NSH keymap 的按键串。`mod` 在任何平台上都同时接受 Command/Win 和 Ctrl,
/// 所以会得到两条;没有主键、写了 keymap 不认识或系统保留的按键时为空。
pub fn keystrokes(shortcut: &str, apple: bool, os: Os) -> Vec<String> {
    let (mut primary, mut meta, mut ctrl, mut alt, mut shift) = (false, false, false, false, false);
    let mut key = String::new();
    for segment in segments(shortcut) {
        let lower = segment.to_lowercase();
        match modifier(&lower) {
            Some(Modifier::Mod) => primary = true,
            Some(Modifier::Meta) => meta = true,
            Some(Modifier::Ctrl) => ctrl = true,
            Some(Modifier::Alt) => alt = true,
            Some(Modifier::Shift) => shift = true,
            None => key = key_name(&lower).to_owned(),
        }
    }
    match key.as_str() {
        "" => return Vec::new(),
        " " => key = "space".into(),
        "+" => key = "plus".into(),
        _ => {}
    }
    // 要按着 Shift 打出来的符号(`?`),keymap 只认 `shift+/` 的写法
    let mut chars = key.chars();
    if let (Some(symbol), None) = (chars.next(), chars.next())
        && let Some(base) = "`1234567890-=[]\\;',./"
            .chars()
            .find(|&base| keymap::shifted(base) == symbol)
    {
        shift = true;
        key = base.to_string();
    }
    let variants: &[(bool, bool)] = if primary {
        &[(true, false), (false, true)]
    } else {
        &[(false, false)]
    };
    variants
        .iter()
        .filter_map(|&(with_meta, with_ctrl)| {
            let mut stroke = String::new();
            for (held, name) in [
                (meta || with_meta, "cmd+"),
                (ctrl || with_ctrl, "ctrl+"),
                (alt, "alt+"),
                (shift, "shift+"),
            ] {
                if held {
                    stroke.push_str(name);
                }
            }
            stroke.push_str(&key);
            let parsed = Keystroke::parse_with(&stroke, apple).ok()?;
            parsed.reserved(os).is_none().then_some(stroke)
        })
        .collect()
}

/// [`use_keyboard_shortcut`] 的选项。
#[derive(Default)]
pub struct ShortcutOptions {
    /// `None` 表示一直启用。
    pub enabled: Option<Prop<bool>>,
    /// 只在焦点位于该元素内时响应;`None` 表示整个窗口。
    pub scope: Option<ElementRef>,
    /// 按住时重复触发。
    pub repeat: Prop<bool>,
}

/// 在当前组件存活期间监听 `shortcut`(`None` 或空串不监听)。匹配后按键被消费,不再走默认行为。
/// 只有一个主键、没有修饰键时,在输入框里打字不会触发;带修饰键的在输入框里也触发。
pub fn use_keyboard_shortcut(
    shortcut: impl Fn() -> Option<SharedString> + 'static,
    handler: impl Fn() + 'static,
    options: ShortcutOptions,
) {
    let ShortcutOptions {
        enabled,
        scope,
        repeat,
    } = options;
    let within = signal(false);
    if let Some(scope) = scope {
        scope.on_focus_in(move || within.set(true));
        scope.on_focus_out(move || within.set(false));
    }
    let handler = Rc::new(handler);
    // 绑定归这次 effect 所有,重跑时自动解除
    effect(move || {
        if enabled.is_some_and(|enabled| !enabled.get()) || (scope.is_some() && !within.get()) {
            return;
        }
        let Some(shortcut) = shortcut() else { return };
        let repeat = repeat.get();
        for stroke in keystrokes(&shortcut, apple_keys(), os()) {
            let modified = ["cmd+", "ctrl+", "alt+"]
                .iter()
                .any(|name| stroke.contains(name));
            let handler = handler.clone();
            on_key_with(
                &stroke,
                KeyOptions {
                    when: if modified {
                        When::Always
                    } else {
                        When::NotEditing
                    },
                    repeat,
                    ..KeyOptions::default()
                },
                move |_| handler(),
            );
        }
    });
}

#[derive(Clone, Copy)]
struct PlatformContext(Prop<Option<bool>>);

/// 当前子树的键帽按哪个平台画:最近的 [`ShortcutPlatform`],否则实际平台。在组件体里调用。
pub fn shortcut_mac() -> impl Fn() -> bool + Copy + 'static {
    let forced = use_context::<PlatformContext>();
    move || {
        forced
            .and_then(|platform| platform.0.get())
            .unwrap_or_else(apple_keys)
    }
}

/// 一个键帽。含字母或数字的键用等宽字体,纯符号用无衬线字体(等宽里的 ⌘ 和箭头比字母小)。
pub fn keycap(
    label: impl Fn() -> SharedString + Clone + 'static,
    tone: impl Fn() -> KbdTone + Copy + 'static,
) -> impl IntoElement {
    let font = label.clone();
    view()
        .flex_row()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .h(px(CAP))
        .min_w(px(CAP))
        .px(px(CAP_PADDING))
        .rounded(radius(|r| r.key))
        .bg(move || -> AdaptiveColor {
            let palette = palette();
            let (base, alpha) = match tone() {
                KbdTone::Default => (palette.foreground, 0.08),
                KbdTone::Inverted => (palette.background, 0.15),
            };
            rgba(base & 0xFFFF_FF00 | (alpha * 255.0_f32).round() as u32).into()
        })
        .child(
            text(label)
                .font_family(move || -> SharedString {
                    if font().chars().any(|c| c.is_ascii_alphanumeric()) {
                        MONO.family.into()
                    } else {
                        SANS.family.into()
                    }
                })
                .text_size(px(CAP_TEXT))
                .line_height(px(CAP_TEXT))
                .font_weight(FontWeight(Weight::NORMAL.wght as u16))
                .font_variation_settings(SharedString::from(format!(
                    "\"opsz\" {}",
                    Weight::NORMAL.opsz
                )))
                .whitespace_nowrap()
                .text_color(move || -> AdaptiveColor {
                    match tone() {
                        KbdTone::Default => color(|p| p.muted_foreground)(),
                        KbdTone::Inverted => color(|p| p.background)(),
                    }
                }),
        )
}

/// 一排键帽,组合顺序不随 RTL 镜像。
pub fn keycaps(
    caps: impl Fn() -> Vec<SharedString> + 'static,
    tone: impl Fn() -> KbdTone + Copy + 'static,
) -> impl IntoElement {
    view()
        .flex_row()
        .flex_shrink_0()
        .direction(LayoutDirection::Ltr)
        .child(dynamic(move || {
            view().flex_row().items_center().gap(px(CAP_GAP)).children(
                caps()
                    .into_iter()
                    .map(|cap| keycap(move || cap.clone(), tone).into_element())
                    .collect::<Vec<_>>(),
            )
        }))
}

/// The props of [`Kbd`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KbdProps {
    /// `inverted` is for dark surfaces such as tooltips and primary buttons.
    #[prop(default)]
    pub tone: Prop<KbdTone>,
    /// The key. Symbols such as ⌘ and ↵ use the sans font.
    #[prop(default)]
    pub children: Prop<SharedString>,
}

/// One key cap.
#[component]
pub fn Kbd(props: KbdProps) -> impl IntoElement {
    keycap(
        move || props.children.get(),
        move || props.tone.get(),
    )
}

/// The props of [`KbdGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KbdGroupProps {
    /// `"mod+shift+p"` shows ⌘⇧P on a Mac and Ctrl Shift P elsewhere; `"⌘K"` shows as
    /// written; each array entry is one cap.
    #[prop(default)]
    pub keys: Prop<Keys>,
    /// Applied to every cap.
    #[prop(default)]
    pub tone: Prop<KbdTone>,
}

/// The caps of a shortcut.
#[component]
pub fn KbdGroup(props: KbdGroupProps) -> impl IntoElement {
    let mac = shortcut_mac();
    keycaps(
        move || group_caps(&props.keys.get(), mac()),
        move || props.tone.get(),
    )
}

/// The props of [`ShortcutPlatform`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ShortcutPlatformProps {
    /// Draw the caps of a Mac (`true`) or of other platforms; unset follows the device.
    #[prop(default)]
    pub mac: Prop<Option<bool>>,
    /// Content that uses this platform.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Chooses the platform the caps below are drawn for.
#[component]
pub fn ShortcutPlatform(props: ShortcutPlatformProps) -> impl IntoElement {
    provide_context(PlatformContext(props.mac));
    view().child(props.children)
}

/// The props of [`KeyboardShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyboardShortcutProps {
    /// Combo in the `KbdGroup` syntax; `null` listens for nothing.
    #[prop(default)]
    pub shortcut: Prop<Option<SharedString>>,
    /// Stops listening while false.
    #[prop(default = true)]
    pub enabled: Prop<bool>,
    /// Fire again while the key is held.
    #[prop(default)]
    pub repeat: Prop<bool>,
    /// With content, listens only while focus is inside it; without, in the whole window.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`KeyboardShortcut`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyboardShortcutEvent {
    /// The shortcut was pressed.
    Shortcut,
}

/// Listens to a shortcut while mounted (`useKeyboardShortcut`). The key press is consumed.
#[component]
pub fn KeyboardShortcut(
    props: KeyboardShortcutProps,
    cx: Scope<KeyboardShortcutEvent>,
) -> impl IntoElement {
    let scope = (!props.children.get_untracked().is_empty()).then(element_ref);
    use_keyboard_shortcut(
        move || props.shortcut.get(),
        move || cx.emit(KeyboardShortcutEvent::Shortcut),
        ShortcutOptions {
            enabled: Some(props.enabled),
            scope,
            repeat: props.repeat,
        },
    );
    match scope {
        Some(scope) => view().element_ref(&scope).child(props.children),
        // 只监听,不占版面
        None => view().absolute(),
    }
}
