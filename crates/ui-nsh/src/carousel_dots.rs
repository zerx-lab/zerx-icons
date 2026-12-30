//! 轮播圆点指示器。手感记录见 `components/carousel-dots/craft.md`。
//!
//! 当前点自身拉长成胶囊(例外 M6),悬停用整组一个 [`highlight`];自动播放按帧累加时间,
//! 把胶囊里的填充条平移进来。

use std::cell::RefCell;
use std::rc::Rc;

use nsh_base::button as base_button;
use nsh_core::TransformKind;
use nsh_core::element::{
    Arg, CallbackArgs, CallbackRet, JsHost, JsIn, JsOwned, JsValue, Owner, PropError, TsTypes,
    layout_rtl,
};
use nsh_core::prelude::*;
use nsh_core::time::{Instant, now};

use crate::primitives::{Group, Tier, group, highlight};
use crate::theme::{RadiusStyle, color, config, palette, reduced_motion};

/// 一页的默认停留时间(ms),是翻页间隔,不是过渡时长。
const DWELL: f64 = 3000.0;
/// 两帧间隔达到它(ms)视为卡顿(后台标签页),这一帧不计时。
const STALL: f64 = 100.0;
const DOT: f32 = 6.0;
const CAPSULE: f32 = 24.0;

/// `autoplay`(TSX:`boolean | { duration?, paused?, loop? }`)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarouselAutoplay {
    pub enabled: bool,
    /// 一页停留的毫秒数。
    pub duration: f64,
    pub paused: bool,
    /// `false` 时最后一页填满后停住。
    pub looped: bool,
}

impl Default for CarouselAutoplay {
    fn default() -> Self {
        Self {
            enabled: false,
            duration: DWELL,
            paused: false,
            looped: true,
        }
    }
}

impl From<bool> for CarouselAutoplay {
    fn from(enabled: bool) -> Self {
        Self {
            enabled,
            ..Self::default()
        }
    }
}

impl JsValue for CarouselAutoplay {
    fn ts_type(_types: &mut TsTypes) -> String {
        "boolean | { duration?: number; paused?: boolean; loop?: boolean }".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(enabled) = value.as_bool() {
            return Ok(enabled.into());
        }
        let mut autoplay = Self::from(true);
        if let Some(duration) = value.field("duration")?.get().as_number() {
            autoplay.duration = duration;
        }
        if let Some(paused) = value.field("paused")?.get().as_bool() {
            autoplay.paused = paused;
        }
        if let Some(looped) = value.field("loop")?.get().as_bool() {
            autoplay.looped = looped;
        }
        Ok(autoplay)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.enabled.to_js(host)
    }
}

/// 作为 prop 传进来的函数(TSX 的函数,或 Rust 的闭包):本身不能比较,按是否同一份比较。
pub struct JsFn<A, R = ()>(Option<Function<A, R>>);

enum Function<A, R> {
    Js(Rc<Callback<A, R>>),
    Rust(Rc<dyn Fn(A) -> R>),
}

impl<A, R> Clone for Function<A, R> {
    fn clone(&self) -> Self {
        match self {
            Function::Js(callback) => Function::Js(callback.clone()),
            Function::Rust(call) => Function::Rust(call.clone()),
        }
    }
}

impl<A, R> JsFn<A, R> {
    /// A Rust closure, for function props set from Rust.
    pub fn new(call: impl Fn(A) -> R + 'static) -> Self {
        Self(Some(Function::Rust(Rc::new(call))))
    }
}

impl<A: CallbackArgs + 'static, R: CallbackRet + 'static> JsFn<A, R> {
    /// 只通知,不要返回值;没传时什么都不做。
    pub(crate) fn post(&self, args: A) {
        match &self.0 {
            Some(Function::Js(callback)) => callback.post(args),
            Some(Function::Rust(call)) => drop(call(args)),
            None => {}
        }
    }

    /// 取返回值交给 `then`:TSX 函数在任务里异步返回,闭包当场返回;没传时不调用。
    pub(crate) fn request(&self, args: A, then: impl FnOnce(R) + 'static) {
        match &self.0 {
            Some(Function::Js(callback)) => {
                let answer = callback.call_async(args);
                spawn(async move {
                    if let Ok(value) = answer.await {
                        then(value);
                    }
                });
            }
            Some(Function::Rust(call)) => then(call(args)),
            None => {}
        }
    }
}

impl<A, R> Clone for JsFn<A, R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<A, R> Default for JsFn<A, R> {
    fn default() -> Self {
        Self(None)
    }
}

impl<A, R> std::fmt::Debug for JsFn<A, R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("JsFn")
    }
}

impl<A, R> PartialEq for JsFn<A, R> {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(Function::Js(a)), Some(Function::Js(b))) => Rc::ptr_eq(a, b),
            (Some(Function::Rust(a)), Some(Function::Rust(b))) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

impl<A: CallbackArgs + 'static, R: CallbackRet + 'static> JsValue for JsFn<A, R> {
    fn ts_type(types: &mut TsTypes) -> String {
        <Option<Callback<A, R>> as Arg>::ts_type(types)
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let callback = <Option<Callback<A, R>> as Arg>::from_js(value)?;
        Ok(Self(callback.map(|callback| Function::Js(Rc::new(callback)))))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        None::<bool>.to_js(host)
    }
}

/// The props of [`CarouselDots`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselDotsProps {
    /// Number of dots.
    pub count: Prop<u32>,
    /// Index of the current dot.
    pub value: Prop<Option<i32>>,
    /// Initial index when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<i32>,
    /// Fills the pill over `duration` (3000ms), then advances. `paused` holds the fill;
    /// `loop` (true) wraps to the first slide.
    #[prop(default)]
    pub autoplay: Prop<CarouselAutoplay>,
    /// Fill from 0 to 1 driven by you; overrides autoplay.
    pub progress: Prop<Option<f64>>,
    /// Accessible name of each dot, `Go to slide N` when left out.
    #[prop(default)]
    pub get_label: Prop<JsFn<u32, String>>,
}

/// The events of a [`CarouselDots`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarouselDotsEvent {
    /// A clicked index, or the next one when autoplay finishes a slide.
    ValueChange(u32),
}

#[derive(Default)]
struct Clock {
    /// 本页走过的比例。
    elapsed: f64,
    /// 本页已经翻过页,`value` 变化之前不再回调。
    advanced: bool,
    /// 上一帧的时间;`Some` 表示帧循环在跑。
    last: Option<Instant>,
    value: i32,
    enabled: bool,
}

#[derive(Clone)]
struct Player {
    clock: Rc<RefCell<Clock>>,
    owner: Rc<Owner>,
    /// 填充条相对胶囊的位移。
    offset: Rc<AnimatedValue>,
    count: Prop<u32>,
    autoplay: Prop<CarouselAutoplay>,
    progress: Prop<Option<f64>>,
    current: Memo<i32>,
    select: Rc<dyn Fn(u32)>,
}

impl Player {
    fn running(&self) -> bool {
        let autoplay = self.autoplay.get_untracked();
        let value = self.current.get_untracked();
        autoplay.enabled
            && !autoplay.paused
            && self.progress.get_untracked().is_none()
            && value >= 0
            && (value as u32) < self.count.get_untracked()
            && !reduced_motion()
    }

    fn paint(&self) {
        let shown = match self.progress.get_untracked() {
            Some(progress) => progress.clamp(0.0, 1.0),
            None if !self.autoplay.get_untracked().enabled => 1.0,
            None if reduced_motion() => 0.0,
            None => self.clock.borrow().elapsed,
        };
        // 填充从行内起始侧进来,RTL 下是右侧
        let toward_start = if untracked(layout_rtl) { -1.0 } else { 1.0 };
        self.offset
            .set(toward_start * (shown as f32 - 1.0) * (CAPSULE - DOT));
    }

    /// 需要走而没在走时启动帧循环。
    fn start(&self) {
        {
            let mut clock = self.clock.borrow_mut();
            if clock.last.is_some() || clock.advanced || !self.running() {
                return;
            }
            clock.last = Some(now());
        }
        self.schedule();
    }

    fn schedule(&self) {
        let player = self.clone();
        self.owner.run(|| {
            request_animation_frame(move |_| player.tick());
        });
    }

    fn tick(self) {
        if !self.running() {
            self.clock.borrow_mut().last = None;
            self.paint();
            return;
        }
        let autoplay = self.autoplay.get_untracked();
        let elapsed = {
            let mut clock = self.clock.borrow_mut();
            let time = now();
            let delta = clock
                .last
                .map_or(0.0, |last| time.duration_since(last).as_secs_f64() * 1000.0);
            clock.last = Some(time);
            if delta < STALL {
                clock.elapsed = (clock.elapsed + delta / autoplay.duration.max(1.0)).min(1.0);
            }
            clock.elapsed
        };
        self.paint();
        if elapsed < 1.0 {
            self.schedule();
            return;
        }
        self.clock.borrow_mut().last = None;
        let value = self.current.get_untracked() as u32;
        let count = self.count.get_untracked();
        if autoplay.looped || value + 1 < count {
            self.clock.borrow_mut().advanced = true;
            (self.select)((value + 1) % count);
        }
    }

    /// 属性变化后:换页或刚打开自动播放时从头计时。
    fn sync(&self) {
        {
            let value = self.current.get_untracked();
            let enabled = self.autoplay.get_untracked().enabled;
            let mut clock = self.clock.borrow_mut();
            if clock.value != value || (enabled && !clock.enabled) {
                clock.elapsed = 0.0;
                clock.advanced = false;
            }
            clock.value = value;
            clock.enabled = enabled;
        }
        self.paint();
        self.start();
    }
}

fn round() -> Length {
    px(if config().radius == RadiusStyle::Sharp {
        0.0
    } else {
        9999.0
    })
    .into()
}

/// 半透明的前景色。
fn ink(share: f32) -> impl Fn() -> AdaptiveColor + Copy + 'static {
    move || {
        let foreground = palette().foreground;
        let alpha = ((foreground & 0xFF) as f32 * share).round() as u32;
        rgba((foreground & !0xFF) | alpha).into()
    }
}

fn dot(
    group: &Group,
    index: u32,
    player: Player,
    label: Signal<SharedString>,
) -> impl IntoElement + use<> {
    let current = player.current;
    let selected = computed(move || current.get() == index as i32);
    let item = group.item(index as usize, || false, move || selected.get());
    // 胶囊宽度:变化时连相邻点一起按布局动画让位,首次渲染不播
    let wide = signal(selected.get_untracked());
    let node = item.node();
    effect(move || {
        let next = selected.get();
        untracked(|| {
            if next != wide.get_untracked() {
                if !reduced_motion() {
                    node.animate_layout(Tier::Moderate.layout());
                }
                wide.set(next);
            }
        });
    });
    let select = player.select.clone();
    let offset = player.offset.clone();
    let track = view()
        .relative()
        .h(px(DOT))
        .w(move || -> Length { px(if wide.get() { CAPSULE } else { DOT }).into() })
        .overflow_hidden()
        .rounded(round)
        .bg(ink(0.15))
        .child(when(selected, move || {
            view()
                .absolute()
                .inset(px(0.0))
                .rounded(round)
                .bg(ink(0.4))
                .bind_transform(TransformKind::TranslateX, &*offset)
                .accessibility_elements_hidden(true)
        }));
    item.attach(view()).child(
        base_button()
            .accessibility_label(move || Some(label.get()))
            .selected(selected)
            .on_press(move || select(index))
            .p(px(6.0))
            .rounded(round)
            .cursor(Cursor::Pointer)
            .focus_visible(|s| {
                s.outline(px(1.0))
                    .outline_color(color(|p| p.focus_ring))
                    .outline_offset(px(0.0))
            })
            .child(track),
    )
}

/// Dot indicators for a carousel; the current dot stretches into a pill.
#[component]
pub fn CarouselDots(
    props: CarouselDotsProps,
    cx: Scope<CarouselDotsEvent>,
) -> impl IntoElement {
    let inner = signal(props.default_value.get_untracked());
    let current = computed(move || props.value.get().unwrap_or_else(|| inner.get()));
    let player = Player {
        clock: Rc::new(RefCell::new(Clock {
            value: current.get_untracked(),
            ..Clock::default()
        })),
        owner: Rc::new(Owner::current()),
        offset: Rc::new(animated_value(0.0)),
        count: props.count,
        autoplay: props.autoplay,
        progress: props.progress,
        current,
        select: Rc::new(move |index: u32| {
            if props.value.get_untracked().is_none() {
                inner.set(index as i32);
            }
            cx.emit(CarouselDotsEvent::ValueChange(index));
        }),
    };
    effect({
        let player = player.clone();
        move || {
            // 订阅决定计时与填充的全部输入
            let _ = (
                current.get(),
                props.autoplay.get(),
                props.progress.get(),
                props.count.get(),
                reduced_motion(),
                layout_rtl(),
            );
            untracked(|| player.sync());
        }
    });

    let group = group();
    let hover = highlight(group.clone()).over_selected();
    let dots = {
        let group = group.clone();
        each(
            move || (0..props.count.get()).collect::<Vec<_>>(),
            |index: &u32| *index,
            move |_, position| {
                let index = position.get_untracked() as u32;
                let label = signal(SharedString::from(format!("Go to slide {}", index + 1)));
                effect(move || {
                    props
                        .get_label
                        .get()
                        .request(index, move |name| label.set(name.into()));
                });
                dot(&group, index, player.clone(), label)
            },
        )
    };
    let row = view()
        .relative()
        .flex_row()
        .items_center()
        .child(hover.follower_view().bg(color(|p| p.hover)).rounded(round))
        .child(dots);
    view()
        .self_start()
        .role(AccessibilityRole::Group)
        .optional_label(Some(SharedString::from("Slides")))
        // 容器只接缝隙里的点击,不占 Tab 位
        .child(hover.attach(row, |_| {}).focusable(false))
}
