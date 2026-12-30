use std::{
	cell::{Cell, OnceCell},
	f64::consts::TAU,
	rc::Rc,
	time::Duration,
};

use brayer::{
	kit::motion,
	sheet,
	ui::{
		Document, EventKind, NodeId, Sheet, Tag,
		anim::{Fill, Keyframe},
		css::{Property, TimingFunction},
	},
};
use serde_json::Value;
use zerx_ui_brayer::{
	Autoplay, CarouselDots, carousel_dots, theme,
	tokens::{EASE_EXIT, Spring},
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "carousel-dots",
	demos: &[("static", r#static), ("autoplay", autoplay), ("playground", playground)],
};

const SHEET: Sheet = sheet!("carousel_dots-demo.css", "carousel_dots.css");

const PAGES: [&str; 4] = ["Home", "Search", "Library", "Settings"];

/// 换页时页名的水平位移。
const SHIFT: f32 = 24.0;

/// 幻灯片框:页名叠在同一格,换页时新旧同时过渡。
#[derive(Clone)]
struct Slides {
	names:   Rc<Vec<NodeId>>,
	current: Rc<Cell<usize>>,
}

impl Slides {
	/// 装一列:幻灯片框在上,点装在返回的容器里。
	fn mount(doc: &mut Document, parent: NodeId, names: &[String]) -> (NodeId, NodeId, Self) {
		theme::use_sheet(doc, &SHEET);
		let column = doc.create(Tag::Div);
		doc.add_class(column, "slides-demo");
		doc.append(parent, column);
		let frame = doc.create(Tag::Div);
		doc.add_class(frame, "slides");
		doc.set_attr(frame, "aria-live", "polite");
		doc.append(column, frame);
		let names = names
			.iter()
			.enumerate()
			.map(|(at, name)| {
				let span = doc.create(Tag::Span);
				doc.set_text(span, name);
				if at == 0 {
					doc.set_attr(span, "data-active", true);
				} else {
					doc.set_attr(span, "aria-hidden", "true");
				}
				doc.append(frame, span);
				span
			})
			.collect();
		(column, frame, Self { names: Rc::new(names), current: Rc::default() })
	}

	/// `direction` 为 1 时新页名从前进方向一侧进来;减少动态效果时框架只留淡入淡出。
	fn show(&self, doc: &mut Document, index: usize, direction: f32) {
		let before = self.current.replace(index);
		if before == index {
			return;
		}
		let shift = SHIFT * direction;
		if let Some(&next) = self.names.get(index) {
			doc.set_attr(next, "data-active", true);
			doc.remove_attr(next, "aria-hidden");
			let spring = Spring::MODERATE;
			let w = f64::from(spring.stiffness).sqrt();
			let easing = TimingFunction::Spring {
				duration: (TAU / w) as f32,
				bounce:   spring.bounce,
			};
			slide(doc, next, (0.0, shift), (1.0, 0.0), spring.duration, easing);
		}
		if let Some(&last) = self.names.get(before) {
			doc.remove_attr(last, "data-active");
			doc.set_attr(last, "aria-hidden", "true");
			let [x1, y1, x2, y2] = EASE_EXIT;
			let easing = TimingFunction::CubicBezier(x1, y1, x2, y2);
			slide(doc, last, (1.0, 0.0), (0.0, -shift), Spring::MODERATE.exit, easing);
		}
	}
}

/// (不透明度, 水平位移) 从 `from` 到 `to`。
fn slide(
	doc: &mut Document,
	node: NodeId,
	from: (f32, f32),
	to: (f32, f32),
	duration: Duration,
	easing: TimingFunction,
) {
	let frame = |(opacity, x): (f32, f32)| {
		Keyframe::new()
			.set(Property::Opacity, opacity)
			.text(Property::Translate, &format!("{x}px 0"))
	};
	let timing = motion::timing(duration.as_secs_f64() * 1000.0, easing, Fill::None);
	doc.animate(node, vec![frame(from), frame(to)], timing);
}

fn names(count: usize) -> Vec<String> {
	(0..count)
		.map(|at| {
			PAGES
				.get(at)
				.map_or_else(|| format!("Slide {}", at + 1), |&page| page.to_owned())
		})
		.collect()
}

/// 点列:换页时驱动幻灯片。自动播放从末页回到首页仍算前进,只有点了前面的点才后退。
fn dots(doc: &mut Document, column: NodeId, slides: Slides, names: Vec<String>, dots: CarouselDots) -> NodeId {
	let clicked = Rc::new(Cell::new(false));
	let click = clicked.clone();
	let root = dots
		.label(move |at| format!("Show {}", names[at]))
		.on_value_change(move |doc, next| {
			let back = click.replace(false) && next < slides.current.get();
			slides.show(doc, next, if back { -1.0 } else { 1.0 });
		})
		.mount(doc, column);
	// 按下与按键都早于点击。
	for kind in [EventKind::PointerDown, EventKind::KeyDown] {
		let clicked = clicked.clone();
		doc.on(root, kind, move |_, _| clicked.set(true));
	}
	root
}

/// 示例 `static`。
fn r#static(doc: &mut Document, parent: NodeId, _props: &Value) {
	let names = names(PAGES.len());
	let (column, _, slides) = Slides::mount(doc, parent, &names);
	dots(doc, column, slides, names, CarouselDots::new(PAGES.len()));
}

fn autoplay(doc: &mut Document, parent: NodeId, _props: &Value) {
	let names = names(PAGES.len());
	let (column, frame, slides) = Slides::mount(doc, parent, &names);
	let root = Rc::new(OnceCell::new());
	// 指针停在幻灯片框上时暂停。
	for (kind, paused) in [(EventKind::PointerEnter, true), (EventKind::PointerLeave, false)] {
		let root = root.clone();
		doc.on(frame, kind, move |doc, ev| {
			if let (true, Some(&dots)) = (ev.target == frame, root.get()) {
				carousel_dots::set_paused(doc, dots, paused);
			}
		});
	}
	let autoplay = CarouselDots::new(PAGES.len()).autoplay(Autoplay::default());
	let _ = root.set(dots(doc, column, slides, names, autoplay));
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let number = |key: &str| props.get(key).and_then(Value::as_f64);
	let on = |key: &str, default| props.get(key).and_then(Value::as_bool).unwrap_or(default);
	let count = number("count").map_or(4, |count| count.max(0.0) as usize);
	let names = names(count);
	let (column, _, slides) = Slides::mount(doc, parent, &names);
	let mut root = CarouselDots::new(count);
	if on("autoplay", false) {
		root = root.autoplay(Autoplay {
			duration: number("duration").map_or_else(
				|| Autoplay::default().duration,
				|ms| Duration::from_secs_f64(ms.max(0.0) / 1000.0),
			),
			paused:   on("paused", false),
			looping:  on("loop", true),
		});
	}
	if on("manualProgress", false) {
		root = root.progress(number("progress").unwrap_or(0.5) as f32);
	}
	dots(doc, column, slides, names, root);
}
