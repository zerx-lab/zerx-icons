//! ThinkingIndicator,行为见 `components/thinking-indicator/craft.md`。
//!
//! 图形的变形与文字扫光全部由样式表完成;这里只按经过的时间换词。

use brayer::{
	sheet,
	ui::{Document, NodeId, Sheet, SvgElement, Tag},
};

use crate::theme::{self, Size};

const SHEET: Sheet = sheet!("thinking_indicator.css");
/// 进行中文字的扫光,ThinkingSteps 共用。
pub(crate) const SHIMMER: Sheet = sheet!("shimmer.css");

/// 读屏只念一次的静态文字。
pub const THINKING_LABEL: &str = "Thinking…";
/// 轮换的词,顺序固定。
pub const THINKING_WORDS: [&str; 4] = ["Thinking", "Pondering", "Planning", "Refining"];

/// 每个词停留的毫秒数。
const WORD_MS: f64 = 4000.0;

/// 思考状态指示。挂载即开始,移除元素即停止。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct ThinkingIndicator {
	hide_icon: bool,
	size:      Option<Size>,
}

impl ThinkingIndicator {
	pub fn new() -> Self {
		Self::default()
	}

	/// 默认显示图形。
	pub fn show_icon(mut self, show: bool) -> Self {
		self.hide_icon = !show;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 返回根元素(`role="status"`)。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHIMMER);
		theme::use_sheet(doc, &SHEET);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-thinking-indicator");
		doc.set_attr(root, "role", "status");
		theme::scope_size(doc, root, self.size);
		doc.append(parent, root);

		let sr = doc.create(Tag::Span);
		doc.set_attr(sr, "data-part", "sr");
		doc.set_text(sr, THINKING_LABEL);
		doc.append(root, sr);

		if !self.hide_icon {
			let svg = doc.create(Tag::Svg);
			doc.set_attr(svg, "data-part", "glyph");
			doc.set_attr(svg, "viewBox", "0 0 24 24");
			doc.set_attr(svg, "aria-hidden", "true");
			doc.append(root, svg);
			let path = doc.create(Tag::SvgElement(SvgElement::Path));
			doc.append(svg, path);
		}

		let words = doc.create(Tag::Span);
		doc.set_attr(words, "data-part", "words");
		doc.set_attr(words, "aria-hidden", "true");
		doc.append(root, words);
		for (index, text) in THINKING_WORDS.into_iter().enumerate() {
			let word = doc.create(Tag::Span);
			doc.set_attr(word, "data-part", "word");
			if index == 0 {
				doc.set_attr(word, "data-state", "active");
			}
			doc.append(words, word);
			let shimmer = doc.create(Tag::Span);
			doc.set_attr(shimmer, "data-zx-shimmer", "");
			doc.set_text(shimmer, text);
			doc.append(word, shimmer);
		}
		let started = doc.now;
		cycle(doc, words, started, 0);
		root
	}
}

/// 按经过的时间取词:窗口回到前台直接是当前的词,不补播积压的换词。
fn cycle(doc: &mut Document, words: NodeId, started: f64, shown: usize) {
	let elapsed = (doc.now - started).max(0.0);
	doc.after_for(words, WORD_MS - elapsed % WORD_MS, move |doc| {
		let elapsed = (doc.now - started).max(0.0);
		let index = if doc.reduced_motion {
			0
		} else {
			// 定时器可能早到不足一毫秒。
			((elapsed + 1.0) / WORD_MS) as usize % THINKING_WORDS.len()
		};
		if index != shown {
			for (i, word) in doc.children(words).to_vec().into_iter().enumerate() {
				if i == index {
					doc.set_attr(word, "data-state", "active");
				} else if i == shown {
					doc.set_attr(word, "data-state", "exit");
				} else {
					doc.remove_attr(word, "data-state");
				}
			}
		}
		cycle(doc, words, started, index);
	});
}
