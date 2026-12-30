//! 键帽、组合键与快捷键监听,行为见 `components/kbd/craft.md`。
//!
//! 快捷键写法用 `+` 连接,修饰键在前、主键在后(`mod+shift+p`)。[`KbdGroup`] 按它画键帽,
//! [`KeyboardShortcut`] 按它监听。

use std::rc::Rc;

use brayer::{
	kit::shortcut_keymap,
	sheet,
	ui::{Document, Event, EventKind, Key, Keymap, NodeId, Sheet, Tag},
};

use crate::theme;

const SHEET: Sheet = sheet!("kbd.css");

/// 画成单个符号的键;不带字母数字的键帽用无衬线字体,已经画好的写法按它们拆开。
const SYMBOLS: &str = "⌘⌃⌥⇧↵⌫⌦⇥↑↓←→";

/// 键帽的色调。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KbdTone {
	/// 普通表面。
	#[default]
	Default,
	/// 深色表面:tooltip、toast、`primary` 按钮。
	Inverted,
}

impl KbdTone {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Default => "default",
			Self::Inverted => "inverted",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"default" => Some(Self::Default),
			"inverted" => Some(Self::Inverted),
			_ => None,
		}
	}
}

/// [`KbdGroup`] 与按钮 `shortcut` 接受的两种写法。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Keys {
	/// `"mod+shift+p"`、`"⌘↵"` 这样的字符串。
	Combo(String),
	/// 每项一个键帽,原样显示。
	Caps(Vec<String>),
}

impl From<&str> for Keys {
	fn from(combo: &str) -> Self {
		Self::Combo(combo.to_owned())
	}
}

impl From<String> for Keys {
	fn from(combo: String) -> Self {
		Self::Combo(combo)
	}
}

impl<const N: usize> From<[&str; N]> for Keys {
	fn from(caps: [&str; N]) -> Self {
		Self::Caps(caps.map(str::to_owned).into())
	}
}

impl From<Vec<String>> for Keys {
	fn from(caps: Vec<String>) -> Self {
		Self::Caps(caps)
	}
}

/// 单个键帽。
#[derive(Clone, Debug)]
pub struct Kbd {
	text: String,
	tone: KbdTone,
}

impl Kbd {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into(), tone: KbdTone::Default }
	}

	pub fn tone(mut self, tone: KbdTone) -> Self {
		self.tone = tone;
		self
	}

	/// 装到 `parent` 下,返回 `<kbd>`。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		cap(doc, parent, &self.text, self.tone)
	}
}

/// 一组键帽。字符串按平台换算(`mod` 显示为 ⌘ 或 Ctrl),数组原样显示。
#[derive(Clone, Debug)]
pub struct KbdGroup {
	keys: Keys,
	tone: KbdTone,
}

impl KbdGroup {
	pub fn new(keys: impl Into<Keys>) -> Self {
		Self { keys: keys.into(), tone: KbdTone::Default }
	}

	pub fn tone(mut self, tone: KbdTone) -> Self {
		self.tone = tone;
		self
	}

	/// 装到 `parent` 下,返回这一组的元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let caps = group_caps(&self.keys, is_mac(doc, parent));
		mount_group(doc, parent, &caps, self.tone)
	}
}

/// 让子树里的 [`KbdGroup`] 按指定平台显示;不设 [`ShortcutPlatform::mac`] 时跟随当前平台。
///
/// 原生目标没有服务端渲染,它只用于固定显示某个平台。键帽在装载时决定字符,
/// 子内容要装到 [`ShortcutPlatform::mount`] 返回的元素里。
#[derive(Clone, Copy, Debug, Default)]
pub struct ShortcutPlatform {
	mac: Option<bool>,
}

impl ShortcutPlatform {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn mac(mut self, mac: bool) -> Self {
		self.mac = Some(mac);
		self
	}

	/// 返回不占布局的容器。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let node = doc.create(Tag::Div);
		doc.add_class(node, "zx-shortcut-platform");
		if let Some(mac) = self.mac {
			doc.set_attr(node, "data-zx-mac", if mac { "true" } else { "false" });
		}
		doc.append(parent, node);
		node
	}
}

/// `node` 处按 Mac 还是其他平台画键帽。
pub fn is_mac(doc: &Document, node: NodeId) -> bool {
	doc
		.inclusive_ancestors(node)
		.find_map(|n| doc.attr(n, "data-zx-mac")?.text().map(|v| v == "true"))
		.unwrap_or_else(|| shortcut_keymap() == Keymap::Apple)
}

/// 装一组已经换算好的键帽。
pub(crate) fn mount_group(
	doc: &mut Document,
	parent: NodeId,
	caps: &[String],
	tone: KbdTone,
) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let group = doc.create(Tag::Span);
	doc.add_class(group, "zx-kbd-group");
	// 组合键的顺序不随 RTL 镜像。
	doc.set_attr(group, "dir", "ltr");
	for text in caps {
		cap(doc, group, text, tone);
	}
	doc.append(parent, group);
	group
}

fn cap(doc: &mut Document, parent: NodeId, text: &str, tone: KbdTone) -> NodeId {
	let node = doc.create(Tag::Kbd);
	doc.add_class(node, "zx-kbd");
	doc.set_attr(node, "data-tone", tone.as_str());
	// 等宽字体里的 ⌘ 和箭头比字母小,纯符号换无衬线字体。
	if !text.chars().any(|c| c.is_ascii_alphanumeric()) {
		doc.set_attr(node, "data-font", "sans");
	}
	doc.set_text(node, text);
	doc.append(parent, node);
	node
}

#[derive(Clone, Copy, PartialEq, Eq)]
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

/// 键名别名换成小写的标准键名。
fn key_alias(lower: &str) -> &str {
	match lower {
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

/// 按 `+` 分段;末尾的 `+` 是主键本身(`mod++`)。
fn segments(shortcut: &str) -> impl Iterator<Item = &str> {
	let mut text = shortcut.trim();
	let plus = text.ends_with('+');
	if plus {
		text = text[..text.len() - 1].trim_end();
		text = text.strip_suffix('+').unwrap_or(text);
	}
	text
		.split('+')
		.map(str::trim)
		.filter(|part| !part.is_empty())
		.chain(plus.then_some("+"))
}

/// 已经画好的写法:一串符号,末尾可带一个字母或数字。
fn predrawn(segment: &str) -> bool {
	let symbols = segment
		.strip_suffix(|c: char| c.is_ascii_alphanumeric())
		.unwrap_or(segment);
	!symbols.is_empty() && symbols.chars().all(|c| SYMBOLS.contains(c))
}

/// 修饰键与命名键在 (Mac, 其他) 上的写法。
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

const fn modifier_name(modifier: Modifier) -> &'static str {
	match modifier {
		Modifier::Mod => "mod",
		Modifier::Meta => "meta",
		Modifier::Ctrl => "ctrl",
		Modifier::Alt => "alt",
		Modifier::Shift => "shift",
	}
}

/// [`KbdGroup`] 要画的键帽。
pub fn group_caps(keys: &Keys, mac: bool) -> Vec<String> {
	let combo = match keys {
		Keys::Caps(caps) => return caps.iter().filter(|c| !c.is_empty()).cloned().collect(),
		Keys::Combo(combo) => combo,
	};
	let mut caps = Vec::new();
	for segment in segments(combo) {
		if predrawn(segment) {
			caps.extend(segment.chars().map(String::from));
			continue;
		}
		let lower = segment.to_lowercase();
		let name = match modifier(&lower) {
			Some(found) => modifier_name(found),
			None => key_alias(&lower),
		};
		if let Some((apple, other)) = cap_label(name) {
			caps.push((if mac { apple } else { other }).to_owned());
			continue;
		}
		let mut chars = name.chars();
		let Some(first) = chars.next() else { continue };
		caps.push(first.to_uppercase().chain(chars).collect());
	}
	caps
}

/// 按字符拆键,不做平台换算(按钮的 `shortcut`):`"⌘↵"` → `⌘` `↵`,`"Ctrl+K"` → `Ctrl` `K`。
pub fn split_shortcut(shortcut: &str) -> Vec<String> {
	const SPLIT: &str = "⌘⌃⌥⇧↵⌫⌦⇥↑↓←→⎋⏎␣";
	let mut caps = Vec::new();
	let mut word = String::new();
	for (index, c) in shortcut.char_indices() {
		let symbol = SPLIT.contains(c);
		// 末尾的 `+` 是键本身。
		let plus = c == '+' && shortcut[index + 1..].trim().is_empty();
		if !(symbol || c == '+' || c.is_whitespace()) {
			word.push(c);
			continue;
		}
		if !word.is_empty() {
			caps.push(std::mem::take(&mut word));
		}
		if symbol || plus {
			caps.push(c.to_string());
		}
	}
	if !word.is_empty() {
		caps.push(word);
	}
	caps
}

/// 画出的键帽换成 `aria-keyshortcuts` 的写法:`⌘` `↵` → `Meta+Enter`。
/// 传屏幕上的键帽([`group_caps`] 或 [`split_shortcut`] 的结果),不要传 `mod+k` 这类写法。
pub fn aria_key_shortcuts<S: AsRef<str>>(caps: &[S]) -> String {
	let mut result = String::new();
	for cap in caps {
		let cap = cap.as_ref();
		if cap.is_empty() {
			continue;
		}
		if !result.is_empty() {
			result.push('+');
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
			// `+` 在 aria-keyshortcuts 里是连接符。
			"+" => "Plus",
			_ => cap,
		};
		result.push_str(name);
	}
	result
}

/// 解析后的组合键。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shortcut {
	/// meta 或 ctrl 任一即可。
	pub primary: bool,
	pub meta:    bool,
	pub ctrl:    bool,
	pub alt:     bool,
	pub shift:   bool,
	/// 小写的键名,写法同 DOM 的 `KeyboardEvent.key`。
	pub key:     String,
}

/// 解析组合键;没有主键时返回 `None`。
pub fn parse_shortcut(shortcut: &str) -> Option<Shortcut> {
	let mut parsed = Shortcut::default();
	for segment in segments(shortcut) {
		let lower = segment.to_lowercase();
		match modifier(&lower) {
			Some(Modifier::Mod) => parsed.primary = true,
			Some(Modifier::Meta) => parsed.meta = true,
			Some(Modifier::Ctrl) => parsed.ctrl = true,
			Some(Modifier::Alt) => parsed.alt = true,
			Some(Modifier::Shift) => parsed.shift = true,
			None => parsed.key = key_alias(&lower).to_owned(),
		}
	}
	(!parsed.key.is_empty()).then_some(parsed)
}

impl Shortcut {
	/// `event`(`KeyDown`)是否就是这组按键。
	pub fn matches(&self, event: &Event) -> bool {
		let Some(key) = event.key else { return false };
		if !key_is(key, &self.key) && !self.matches_physical(key, event) {
			return false;
		}
		let held = event.mods.physical(shortcut_keymap());
		let modifiers = if self.primary {
			held.meta || held.ctrl
		} else {
			held.meta == self.meta && held.ctrl == self.ctrl
		};
		// 大写字母和上档符号本身带 Shift,所以只在声明了 `shift` 时要求。
		modifiers && held.alt == self.alt && (!self.shift || held.shift)
	}

	/// 物理键只在字符靠不住时用:按了 ⌥,或非拉丁布局。否则 Dvorak/AZERTY 会按物理位置误判。
	fn matches_physical(&self, key: Key, event: &Event) -> bool {
		let mut chars = self.key.chars();
		let (Some(wanted), None) = (chars.next(), chars.next()) else {
			return false;
		};
		if !wanted.is_ascii_alphanumeric() {
			return false;
		}
		if !event.mods.alt && matches!(key, Key::Char(c) if c.is_ascii_alphanumeric()) {
			return false;
		}
		let code = event.physical.code.name();
		let (prefix, wanted) = if wanted.is_ascii_digit() {
			("Digit", wanted)
		} else {
			("Key", wanted.to_ascii_uppercase())
		};
		code
			.strip_prefix(prefix)
			.is_some_and(|rest| rest.chars().eq([wanted]))
	}

	fn has_modifier(&self) -> bool {
		self.primary || self.meta || self.ctrl || self.alt
	}
}

fn key_is(key: Key, name: &str) -> bool {
	let fixed = match key {
		Key::Char(c) => return name.chars().eq(c.to_lowercase()),
		Key::F(n) => return name.strip_prefix('f').and_then(|v| v.parse().ok()) == Some(n),
		Key::Enter => "enter",
		Key::Escape => "escape",
		Key::Tab => "tab",
		Key::Backspace => "backspace",
		Key::Delete => "delete",
		Key::Left => "arrowleft",
		Key::Right => "arrowright",
		Key::Up => "arrowup",
		Key::Down => "arrowdown",
		Key::Home => "home",
		Key::End => "end",
		Key::PageUp => "pageup",
		Key::PageDown => "pagedown",
		Key::Space => " ",
		Key::Other(_) => return false,
	};
	name == fixed
}

type Handler = Rc<dyn Fn(&mut Document)>;

#[derive(Clone)]
struct Entry {
	id:       u64,
	owner:    NodeId,
	shortcut: Option<Shortcut>,
	enabled:  bool,
	repeat:   bool,
	scope:    Option<NodeId>,
	handler:  Handler,
}

/// 文档里全部的监听,按登记顺序匹配。
#[derive(Default)]
struct Registry {
	listening: bool,
	next:      u64,
	entries:   Vec<Entry>,
}

/// 快捷键监听,对应 Web 版的 `useKeyboardShortcut`,不画任何东西。
///
/// 监听挂在文档根上:模态对话框打开时框架把按键限制在对话框内,这里收不到,
/// 对话框内部要在自己的元素上监听并用 [`Shortcut::matches`] 判断。
#[must_use = "调用 `attach` 才开始监听"]
pub struct KeyboardShortcut {
	shortcut: Option<Shortcut>,
	enabled:  bool,
	repeat:   bool,
	scope:    Option<NodeId>,
	handler:  Handler,
}

/// [`KeyboardShortcut::attach`] 的返回值,用来改写法或停用。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutListener(u64);

impl KeyboardShortcut {
	/// `shortcut` 与 [`KbdGroup`] 写法相同;空串不监听。
	pub fn new(shortcut: &str, handler: impl Fn(&mut Document) + 'static) -> Self {
		Self {
			shortcut: parse_shortcut(shortcut),
			enabled:  true,
			repeat:   false,
			scope:    None,
			handler:  Rc::new(handler),
		}
	}

	pub fn enabled(mut self, enabled: bool) -> Self {
		self.enabled = enabled;
		self
	}

	/// 按住时重复触发。
	pub fn repeat(mut self, repeat: bool) -> Self {
		self.repeat = repeat;
		self
	}

	/// 只在焦点位于 `scope` 内时响应。
	pub fn scope(mut self, scope: NodeId) -> Self {
		self.scope = Some(scope);
		self
	}

	/// 开始监听,直到 `owner` 从文档里移除。
	pub fn attach(self, doc: &mut Document, owner: NodeId) -> ShortcutListener {
		let root = doc.root();
		let mut entries = std::mem::take(&mut doc.ext::<Registry>().entries);
		entries.retain(|entry| doc.contains(entry.owner));
		let registry = doc.ext::<Registry>();
		registry.next += 1;
		let id = registry.next;
		entries.push(Entry {
			id,
			owner,
			shortcut: self.shortcut,
			enabled: self.enabled,
			repeat: self.repeat,
			scope: self.scope,
			handler: self.handler,
		});
		registry.entries = entries;
		if !std::mem::replace(&mut registry.listening, true) {
			doc.on(root, EventKind::KeyDown, on_key);
		}
		ShortcutListener(id)
	}
}

impl ShortcutListener {
	/// `None` 或空串时暂不监听。
	pub fn set_shortcut(self, doc: &mut Document, shortcut: Option<&str>) {
		self.update(doc, |entry| entry.shortcut = shortcut.and_then(parse_shortcut));
	}

	pub fn set_enabled(self, doc: &mut Document, enabled: bool) {
		self.update(doc, |entry| entry.enabled = enabled);
	}

	fn update(self, doc: &mut Document, change: impl FnOnce(&mut Entry)) {
		let entries = &mut doc.ext::<Registry>().entries;
		if let Some(entry) = entries.iter_mut().find(|entry| entry.id == self.0) {
			change(entry);
		}
	}
}

fn on_key(doc: &mut Document, event: &mut Event) {
	if event.is_prevented() {
		return;
	}
	let mut entries = std::mem::take(&mut doc.ext::<Registry>().entries);
	entries.retain(|entry| doc.contains(entry.owner));
	let hit = entries
		.iter()
		.find(|entry| accepts(doc, entry, event))
		.map(|entry| entry.handler.clone());
	doc.ext::<Registry>().entries = entries;
	if let Some(handler) = hit {
		event.prevent();
		handler(doc);
	}
}

fn accepts(doc: &Document, entry: &Entry, event: &Event) -> bool {
	let Some(shortcut) = &entry.shortcut else {
		return false;
	};
	if !entry.enabled || (event.repeat && !entry.repeat) || !shortcut.matches(event) {
		return false;
	}
	// 不带修饰键的键在输入框里是打字。
	if !shortcut.has_modifier() && takes_text(doc, event.target) {
		return false;
	}
	let focused = doc.focused();
	match entry.scope {
		Some(scope) => focused.is_some_and(|node| doc.inclusive_ancestors(node).any(|n| n == scope)),
		// 嵌入式示例这类区域里的按键归它自己。
		None => !focused.is_some_and(|node| {
			doc
				.inclusive_ancestors(node)
				.any(|n| doc.attr(n, "data-keyboard-scope").is_some_and(|v| v.text().is_some()))
		}),
	}
}

fn takes_text(doc: &Document, node: NodeId) -> bool {
	matches!(doc.node(node).tag(), Some(Tag::Input | Tag::Textarea))
		|| doc
			.inclusive_ancestors(node)
			.find_map(|n| doc.attr(n, "contenteditable")?.text().map(|v| v != "false"))
			.unwrap_or(false)
}
