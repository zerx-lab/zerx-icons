//! 多方监听同一个元素的尺寸。
//!
//! `Document::observe_size` 每个元素只留一个回调,后注册的会顶掉前面的;组件和原语一律用 [`watch`]。

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Document, NodeId};

type Callback = Rc<dyn Fn(&mut Document)>;

struct Watchers(Rc<RefCell<Vec<Callback>>>);

/// `node` 第一次布局后、以及之后每次尺寸变化后调用 `f`,在当帧绘制之前。
pub fn watch(doc: &mut Document, node: NodeId, f: impl Fn(&mut Document) + 'static) {
	if let Some(watchers) = doc.state::<Watchers>(node) {
		watchers.0.borrow_mut().push(Rc::new(f));
		// 让新回调也收到一次当前尺寸。
		doc.renotify_size(node);
		return;
	}
	let list: Rc<RefCell<Vec<Callback>>> = Rc::new(RefCell::new(vec![Rc::new(f) as Callback]));
	doc.set_state(node, Watchers(list.clone()));
	doc.observe_size(node, move |doc, _, _| {
		let callbacks = list.borrow().clone();
		for callback in callbacks {
			callback(doc);
		}
	});
}
