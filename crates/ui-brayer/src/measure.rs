//! 量文字的自然宽度,用来判断是否被省略号截断。
//!
//! 框架的 `scroll_size` 不含省略掉的部分,这里临时放一个不换行的副本量它。

use brayer::ui::{Document, NodeId, Tag};

/// `label` 的文字不换行、不截断时的宽度(布局像素)。会立即排版,只在需要时调用。
pub(crate) fn natural_width(doc: &mut Document, label: NodeId) -> f32 {
	let Some(parent) = doc.parent(label) else {
		return 0.0;
	};
	let text = doc.text_content(label);
	text_width(doc, parent, &text)
}

/// `text` 放在 `parent` 里不换行时的宽度,用于输入框的值这类不是文本节点的内容。
pub(crate) fn text_width(doc: &mut Document, parent: NodeId, text: &str) -> f32 {
	let probe = doc.create(Tag::Span);
	doc.set_style(probe, "position: absolute; left: 0; top: 0; visibility: hidden; white-space: nowrap");
	doc.set_text(probe, text);
	doc.append(parent, probe);
	doc.rect(probe);
	let width = doc.box_size(probe).w;
	doc.remove(probe);
	width
}

/// `label` 是否被截断。
pub(crate) fn is_cut(doc: &mut Document, label: NodeId) -> bool {
	natural_width(doc, label) > doc.box_size(label).w + 0.5
}
