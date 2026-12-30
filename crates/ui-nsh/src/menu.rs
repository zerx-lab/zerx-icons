//! 菜单引擎:弹层开合与定位、行的登记与键盘、typeahead、搜索框、子菜单安全区,以及
//! [`MenuItem`] 这一行。手感记录见 `components/dropdown/craft.md`。下拉菜单之外的
//! 右键菜单、选择器、组合框等也用这里的 [`Menu`]、[`Panel`]、[`popup`] 和 [`body`]。
//!
//! 组合框、自动完成和命令菜单用「虚拟焦点」的面板([`Kind::virtual_focus`]):焦点一直
//! 留在输入框,行只靠高亮指向,按键由输入框转给面板。

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Duration;

use nsh_core::canvas::{LineCap, LineJoin};
use nsh_core::element::{Painter, input, layout_rtl};
use nsh_core::keymap::When;
use nsh_core::platform::InputModality;
use nsh_core::prelude::*;
use nsh_core::time::{Instant, now};
use nsh_core::{Checked, FadingEdge, SvgPaint};

use crate::glyphs::{Glyph, STROKE_WIDTH, glyph, path_glyph, stroke_scope};
use crate::kbd::{KbdTone, Keys, group_caps, keycaps, shortcut_mac};
use crate::primitives::{
    Group, Highlight, Rect, Tier, color_transition, fade, group, highlight, indicator, merge,
    presence_popup,
};
use crate::theme::{
    POPUP_OFFSET, POPUP_SHADOW, RadiusStyle, Size, box_shadows, color, config, current_size,
    palette, provide_surface, raise_surface, reduced_motion, sizes,
};
use crate::tokens::{FontWeight as Weight, Palette, Radii};
use crate::typography::{TextRole, typed};

/// 外层(侧栏)要知道里面开着几个弹层:提供它,子树里的弹层开着时各记一次。
#[derive(Clone, Copy)]
pub(crate) struct PopupCount(pub Signal<u32>);

/// 在这样的行里,下拉菜单与其触发器的包裹层撑满整行。
#[derive(Clone, Copy)]
pub(crate) struct FillRow;

/// `flag` 为真期间给 `count` 加一。
pub(crate) fn track_count(count: Signal<u32>, flag: Memo<bool>) {
    let held = stored(false);
    effect(move || {
        let on = flag.get();
        if held.with(|held| std::mem::replace(held, on)) != on {
            untracked(|| {
                count.update(|count| {
                    if on {
                        *count += 1;
                    } else {
                        *count = count.saturating_sub(1);
                    }
                });
            });
        }
    });
    cleanup(move || {
        if held.try_with(|held| *held) == Some(true) && count.try_get().is_some() {
            count.update(|count| *count = count.saturating_sub(1));
        }
    });
}

/// 下拉菜单与触发器的包裹层:默认贴着内容,在 [`FillRow`] 里撑满。
pub(crate) fn trigger_box(children: Prop<Children>) -> View {
    let fill = use_context::<FillRow>().is_some();
    let wrapper = view().flex_col();
    if fill {
        wrapper.w_full().min_w(px(0.0))
    } else {
        wrapper.items_start()
    }
    .child(children)
}

/// 面板内边距与行间距。
const PADDING: f32 = 4.0;
const ROW_GAP: f32 = 2.0;
/// 弹层与常驻面板的最小宽度、子菜单宽度、弹层最大高度。
pub(crate) const PANEL_WIDTH: f32 = 288.0;
const SUB_WIDTH: f32 = 224.0;
const MAX_HEIGHT: f32 = 480.0;
/// 与锚点的默认间距;子菜单从触发行量起,扣掉父面板内边距后两个面板相隔 2。
const SIDE_OFFSET: f32 = 6.0;
const SUB_ALIGN_OFFSET: f32 = -4.0;
/// 滚动渐隐与键盘滚动的留白。
const FADE: f32 = 32.0;
const TYPEAHEAD_RESET: Duration = Duration::from_millis(500);
/// 指针停在子菜单触发行上多久后打开。
const SUB_OPEN_DELAY: Duration = Duration::from_millis(100);
/// 安全区里停下多久后关闭。
const SAFE_LINGER: Duration = Duration::from_millis(40);
/// 指针速度低于它(px/ms)视为停下。
const SAFE_SPEED: f32 = 0.1;
/// trigger 按下超过它之后,在行上松开才算选中。
const DRAG_ARM: Duration = Duration::from_millis(200);
/// 悬停打开的菜单,指针离开 trigger 与面板后至少留这么久,够它跨过两者之间的缝隙。
const PREVIEW_GRACE: Duration = Duration::from_millis(100);
/// 勾的路径长度(24 网格)。
const CHECK_LENGTH: f32 = 23.0;
const DIMMED: f32 = 0.5;

/// 菜单面板用的圆角:pill 主题下仍按 rounded 取值。
fn menu_radii() -> &'static Radii {
    match config().radius {
        RadiusStyle::Sharp => &Radii::SHARP,
        _ => &Radii::ROUNDED,
    }
}

fn menu_radius(pick: fn(&Radii) -> f32) -> impl Fn() -> Length + Copy + 'static {
    move || px(pick(menu_radii())).into()
}

/// 颜色的不透明度乘上 `share`。
fn faded(color: u32, share: f32) -> u32 {
    let mut bytes = color.to_be_bytes();
    bytes[3] = (f32::from(bytes[3]) * share).round() as u8;
    u32::from_be_bytes(bytes)
}

fn rgb(value: u32) -> AdaptiveColor {
    rgba(value).into()
}

/// 行的左右内边距与行内间距。
fn row_spacing(size: Size) -> (f32, f32) {
    match size {
        Size::Default => (8.0, 8.0),
        Size::Compact => (6.0, 4.0),
    }
}

/// 把字符串子节点包进文字元素。
pub(crate) fn texts(children: Prop<Children>) -> View {
    view()
        .flex_row()
        .items_center()
        .justify_center()
        .children_each(children, |child, _| {
            if child.__is_string() {
                text("").child(child).into_element()
            } else {
                child.into_element()
            }
        })
}

/// 弹层打开后焦点落在哪。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    First,
    Last,
    /// 不移焦点(指针打开的子菜单、悬停预览)。
    None,
}

/// 菜单为什么关。决定焦点去向,以及只关这一层还是整棵。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Close {
    /// 再按 trigger、`Escape`、`←`:只关这一层,焦点回锚点。
    Return,
    /// 选中一行:整棵关,焦点回根 trigger。
    Select,
    /// `Tab`:整棵关,焦点按页面顺序从根 trigger 处继续。
    Tab { forward: bool },
    /// 点外部、指针离开:只关这一层,焦点不动。
    Quiet,
}

/// 选择器确认后弹层再停留的时间,让勾画完、背景滑到新行。
const SELECT_LINGER: Duration = Duration::from_millis(300);
/// 选择器按住拖选:未选行纵向移动超过它,或打开超过 [`SELECT_HOLD`],松开才算选中。
const SELECT_SLOP: f32 = 8.0;
const SELECT_HOLD: Duration = Duration::from_millis(400);
const LIST_MAX_HEIGHT: f32 = 300.0;

/// 弹层和行的种类:几处行为随它不同。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Kind {
    #[default]
    Menu,
    /// 选值的列表框(`components/select/craft.md`)。
    Select,
    /// 组合框与自动完成的弹层:焦点在输入框(`components/combobox/craft.md`)。
    Combo,
    /// 命令菜单常在的列表:焦点在输入框,没有弹层。
    Command,
}

impl Kind {
    /// 行是选项而不是菜单项,弹层宽度跟着锚点与内容。
    fn listbox(self) -> bool {
        self != Kind::Menu
    }

    /// 焦点留在输入框,行不可聚焦。
    fn virtual_focus(self) -> bool {
        matches!(self, Kind::Combo | Kind::Command)
    }

    fn max_height(self) -> f32 {
        if self.listbox() {
            LIST_MAX_HEIGHT
        } else {
            MAX_HEIGHT
        }
    }
}

/// 打字定位的缓冲:停 500ms 清空,连续敲同一个字母在以它开头的项之间轮换。
#[derive(Clone, Copy)]
pub(crate) struct Typeahead {
    typed: Stored<String>,
    pub typing: Signal<bool>,
    pause: Stored<Option<Spawned<()>>>,
}

impl Typeahead {
    pub fn new() -> Self {
        Typeahead {
            typed: stored(String::new()),
            typing: signal(false),
            pause: stored(None),
        }
    }

    /// 记下 `typed`,在 `len` 个可选项里找匹配:`current` 是当前项,`label` 给出各项标签。
    pub fn find(
        self,
        typed: &str,
        len: usize,
        current: Option<usize>,
        label: impl Fn(usize) -> SharedString,
    ) -> Option<usize> {
        let query = self.typed.with(|query| {
            query.push_str(&typed.to_lowercase());
            query.clone()
        });
        self.typing.set(true);
        let task = set_timeout(TYPEAHEAD_RESET, move || {
            self.pause.replace(None);
            self.typed.with(String::clear);
            self.typing.set(false);
        });
        if let Some(old) = self.pause.replace(Some(task)) {
            old.cancel();
        }
        let first = query.chars().next()?;
        let cycling = query.chars().all(|c| c == first);
        let needle = if cycling { first.to_string() } else { query };
        let start = match current {
            Some(at) if cycling => at + 1,
            Some(at) => at,
            None => 0,
        };
        (0..len)
            .map(|i| (start + i) % len)
            .find(|&at| label(at).to_lowercase().starts_with(&needle))
    }
}

/// 一层弹层的开合。根由 `DropdownMenu` 之类建,子菜单由 `DropdownSub` 建。
#[derive(Clone)]
pub(crate) struct Menu {
    kind: Kind,
    /// 按下 trigger 时的纵坐标,选择器拖选用。
    drag_from: Stored<f32>,
    /// 弹层挂载着时它的面板:给实例不随弹层重建的行、和弹层外的输入框用。
    panel: Signal<Option<Panel>>,
    open: Memo<bool>,
    own: Signal<bool>,
    report: Rc<dyn Fn(bool)>,
    disabled: Prop<bool>,
    anchor: Stored<ElementRef>,
    /// 弹层内容,交还焦点时用。
    content: ElementRef,
    pending: Signal<Option<Target>>,
    /// 悬停打开的预览:焦点不动、没有遮挡层。
    preview: Signal<bool>,
    /// 这次预览是 [`Menu::quiet`] 开的,指针移出不关。
    quiet: Stored<bool>,
    /// 子菜单所在的面板。
    host: Option<Panel>,
    /// 子菜单的触发行 id。
    row: Stored<Option<usize>>,
    /// trigger 按下的时刻,松开前一直留着。
    drag: Stored<Option<Instant>>,
    timer: Stored<Option<Spawned<()>>>,
    safe: Signal<bool>,
    zone: Stored<Zone>,
    /// 弹层摆在页面上的这一点,而不是锚点旁(右键菜单)。
    point: Signal<Option<Point<Points>>>,
    /// 虚拟焦点弹层的锚点在页面上的位置:遮挡层在这里挖空。
    hole: Signal<Option<Rect>>,
    /// 虚拟焦点弹层要不要铺遮挡层。
    shielded: Signal<bool>,
    /// 行一变就高亮首行。
    auto_first: Stored<bool>,
    /// 关闭时把焦点给锚点里的第一个可聚焦元素,而不是锚点自己。
    into_anchor: Stored<bool>,
}

impl Menu {
    /// `open` 有值即受控;`report` 在请求开合时调用。
    pub fn new(
        open: Prop<Option<bool>>,
        default_open: bool,
        disabled: Prop<bool>,
        report: impl Fn(bool) + 'static,
    ) -> Self {
        let host = use_context::<Panel>();
        Self::build(Kind::Menu, host, open, default_open, disabled, report)
    }

    /// 指定种类的根弹层:即使放在别的面板里也不是子菜单。
    pub fn root(
        kind: Kind,
        open: Prop<Option<bool>>,
        default_open: bool,
        disabled: Prop<bool>,
        report: impl Fn(bool) + 'static,
    ) -> Self {
        Self::build(kind, None, open, default_open, disabled, report)
    }

    fn build(
        kind: Kind,
        host: Option<Panel>,
        open: Prop<Option<bool>>,
        default_open: bool,
        disabled: Prop<bool>,
        report: impl Fn(bool) + 'static,
    ) -> Self {
        let own = signal(default_open);
        let is_open = computed(move || open.get().unwrap_or_else(|| own.get()));
        if let Some(PopupCount(count)) = use_context::<PopupCount>() {
            track_count(count, computed(move || is_open.get()));
        }
        let menu = Menu {
            kind,
            drag_from: stored(0.0),
            panel: signal(None),
            open: is_open,
            own,
            report: Rc::new(report),
            disabled,
            anchor: stored(element_ref()),
            content: element_ref(),
            pending: signal(default_open.then_some(Target::First)),
            preview: signal(false),
            quiet: stored(false),
            host,
            row: stored(None),
            drag: stored(None),
            timer: stored(None),
            safe: signal(false),
            zone: stored(Zone::default()),
            point: signal(None),
            hole: signal(None),
            shielded: signal(true),
            auto_first: stored(false),
            into_anchor: stored(false),
        };
        // 父菜单关了,子菜单跟着关,下次打开不带着它。
        if let Some(parent) = menu.host.as_ref().and_then(Panel::menu) {
            let child = menu.clone();
            effect(move || {
                if !parent.open.get() {
                    untracked(|| child.close(Close::Quiet));
                }
            });
        }
        menu
    }

    /// 随页面打开的面板不抢焦点、不挡页面,直到使用者自己操作它或点在外面关掉。
    /// 按默认打开的菜单调用;之后再开就是普通菜单。
    pub fn quiet(self) -> Self {
        self.pending.set(None);
        self.preview.set(true);
        self.quiet.replace(true);
        self
    }

    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    pub fn is_open_untracked(&self) -> bool {
        self.open.get_untracked()
    }

    pub fn is_sub(&self) -> bool {
        self.host.is_some()
    }

    fn set(&self, next: bool) {
        self.cancel_timer();
        if self.open.get_untracked() != next {
            self.own.set(next);
            (self.report)(next);
        }
    }

    /// 打开;`preview` 为悬停预览。
    pub fn show(&self, target: Target, preview: bool) {
        if self.disabled.get_untracked() {
            return;
        }
        self.quiet.replace(false);
        self.preview.set(preview);
        self.pending.set(Some(target));
        if let Some(host) = &self.host {
            host.open_sub(Some(self.clone()));
        }
        self.set(true);
    }

    pub fn close(&self, why: Close) {
        self.cancel_timer();
        self.safe.set(false);
        self.drag.replace(None);
        if !self.open.get_untracked() {
            return;
        }
        let parent = self.host.as_ref().and_then(Panel::menu);
        match (why, parent) {
            // 焦点本来就在输入框,关掉即可
            _ if self.kind.virtual_focus() => self.set(false),
            (Close::Select | Close::Tab { .. }, Some(parent)) => {
                self.set(false);
                parent.close(why);
            }
            (Close::Return | Close::Select, _) => {
                let anchor = self.anchor.get();
                if self.into_anchor.get() {
                    // 锚点不可聚焦时,它之后的第一站就是它里面的第一个元素
                    anchor.focus_past(self.content, true);
                } else {
                    anchor.focus_back(self.content);
                }
                self.set(false);
            }
            (Close::Tab { forward }, None) => {
                self.anchor.get().focus_past(self.content, forward);
                self.set(false);
            }
            (Close::Quiet, _) => self.set(false),
        }
        if let Some(host) = &self.host {
            host.sub_closed(self);
        }
    }

    fn cancel_timer(&self) {
        if let Some(task) = self.timer.replace(None) {
            task.cancel();
        }
    }

    fn after(&self, delay: Duration, run: impl FnOnce(Menu) + 'static) {
        let menu = self.clone();
        let task = set_timeout(delay, move || run(menu));
        if let Some(old) = self.timer.replace(Some(task)) {
            old.cancel();
        }
    }

    fn same(&self, other: &Menu) -> bool {
        self.content.node() == other.content.node() && Rc::ptr_eq(&self.report, &other.report)
    }

    /// trigger 按下或按下键盘上的打开键:开着就关,关着就开。
    pub fn toggle(&self) {
        if self.open.get_untracked() {
            if self.preview.get_untracked() && !self.quiet.get() {
                // 点击把预览固定下来。
                self.preview.set(false);
                self.pending.set(Some(Target::First));
            } else {
                self.close(Close::Return);
            }
        } else {
            self.show(Target::First, false);
        }
    }

    /// 弹层的锚点元素,通常是 trigger。
    pub fn set_anchor(&self, anchor: ElementRef) {
        self.anchor.replace(anchor);
    }

    /// trigger 上按下,开始可能的「按住、拖到某行、松开」。
    pub fn press_started(&self) {
        self.drag.replace(Some(now()));
    }

    pub fn press_ended(&self) {
        self.drag.replace(None);
    }

    fn drag_armed(&self) -> bool {
        self.drag
            .get()
            .is_some_and(|since| now().duration_since(since) >= DRAG_ARM)
    }

    /// 从 trigger 拖到行上、在纵坐标 `y` 处松开是否算选中。
    fn drag_picks(&self, y: f32, checked: bool) -> bool {
        if self.kind != Kind::Select {
            return self.drag_armed();
        }
        self.drag.get().is_some_and(|since| {
            now().duration_since(since) >= SELECT_HOLD
                || (!checked && (y - self.drag_from.get()).abs() >= SELECT_SLOP)
        })
    }

    pub fn press_at(&self, y: f32) {
        self.drag_from.replace(y);
    }

    /// 见 `into_anchor`;锚点是一块区域(右键菜单的触发区)时用。
    pub fn return_into_anchor(&self, on: bool) {
        self.into_anchor.replace(on);
    }

    /// 摆在页面坐标 `at` 处;右键菜单每次打开前调用。
    pub fn set_point(&self, at: Point<Points>) {
        self.point.set(Some(at));
    }

    /// 行一变就高亮首行(组合框),否则清掉高亮(自动完成)。
    pub fn set_auto_first(&self, on: bool) {
        self.auto_first.replace(on);
    }

    /// 下次行量好后把高亮放到 `target`。
    pub fn aim(&self, target: Target) {
        self.pending.set(Some(target));
    }

    /// 虚拟焦点弹层的遮挡层开关。
    pub fn set_shielded(&self, on: bool) {
        self.shielded.set(on);
    }

    /// 重新量锚点,挖空处跟着它走。
    pub fn remeasure(&self) {
        let (anchor, hole) = (self.anchor.get(), self.hole);
        spawn(async move {
            if let Some(at) = anchor.measure().await {
                hole.try_set(Some(measured(at.page, at.frame.size)));
            }
        });
    }

    /// 弹层本体,关着时不指向任何元素。
    pub fn popup_ref(&self) -> ElementRef {
        self.content
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled.get()
    }

    /// 弹层挂载着时它的面板。
    pub fn panel(&self) -> Option<Panel> {
        self.panel.get()
    }

    /// trigger 的按下与按压回调:桌面端指针按下当帧开合,触摸、键盘和读屏走按压。
    pub fn trigger_press(
        &self,
        disabled: impl Fn() -> bool + Clone + 'static,
    ) -> (impl Fn() + 'static, impl Fn() + 'static) {
        let pressed = stored(false);
        let (down, up, off) = (self.clone(), self.clone(), disabled.clone());
        (
            move || {
                if is_desktop() && !off() {
                    pressed.replace(true);
                    down.toggle();
                    if down.is_open_untracked() {
                        down.press_started();
                    }
                }
            },
            move || {
                up.press_ended();
                if !pressed.replace(false) && !disabled() {
                    up.toggle();
                }
            },
        )
    }

    /// trigger 聚焦且弹层关着时,`↓` / `↑` 打开。
    pub fn open_on_arrows(&self, focused: Signal<bool>, disabled: impl Fn() -> bool + Clone + 'static) {
        let menu = self.clone();
        effect(move || {
            if !focused.get() || menu.is_open() {
                return;
            }
            for (stroke, target) in [("down", Target::First), ("up", Target::Last)] {
                let (menu, disabled) = (menu.clone(), disabled.clone());
                on_key_with(
                    stroke,
                    KeyOptions {
                        when: When::NotEditing,
                        for_focus: true,
                        ..Default::default()
                    },
                    move |_| {
                        if !disabled() {
                            menu.show(target, false);
                        }
                    },
                );
            }
        });
    }

    /// `openOnHover`:指针停在 trigger 上 `delay` 后打开预览。
    pub fn hover_trigger(&self, entered: bool, delay: Duration, close_delay: Duration) {
        if entered {
            self.cancel_timer();
            if !self.open.get_untracked() {
                self.after(delay, |menu| menu.show(Target::None, true));
            }
        } else if !self.open.get_untracked() {
            self.cancel_timer();
        } else if self.preview.get_untracked() {
            self.leave_preview(close_delay);
        }
    }

    fn leave_preview(&self, close_delay: Duration) {
        self.after(close_delay.max(PREVIEW_GRACE), |menu| {
            menu.close(Close::Quiet)
        });
    }
}

/// 一行在面板里的登记。
#[derive(Clone)]
struct Row {
    node: ElementRef,
    label: Prop<SharedString>,
    checked: Prop<Option<bool>>,
    activate: Rc<dyn Fn(bool)>,
    sub: Option<Menu>,
}

/// 搜索框交给面板画在顶部的内容。
#[derive(Clone)]
struct Search {
    value: Rc<dyn Fn() -> SharedString>,
    set: Rc<dyn Fn(SharedString)>,
    placeholder: Prop<SharedString>,
    auto_focus: bool,
}

struct PanelState {
    menu: Option<Menu>,
    kind: Kind,
    multiple: Prop<bool>,
    group: Group,
    highlight: Highlight,
    /// 常驻面板的键盘焦点环。
    ring: Highlight,
    rows: Stored<BTreeMap<usize, Row>>,
    next: Stored<usize>,
    /// 键盘焦点所在的行。
    focused: Signal<Option<usize>>,
    /// 这次聚焦是指针带来的,不算键盘高亮。
    pointed: Stored<Option<usize>>,
    sub: Stored<Option<Menu>>,
    sub_open: Signal<bool>,
    search: Stored<Option<Search>>,
    searching: Signal<bool>,
    search_ref: ElementRef,
    search_focused: Signal<bool>,
    typeahead: Typeahead,
    viewport: ElementRef,
    /// 滚动偏移与可视高度。
    offset: Stored<(f32, f32)>,
    /// 最近一次有行时列表的高度。
    height: Signal<f32>,
    /// 虚拟焦点面板上一次见到的行顺序。
    seen: Stored<Vec<usize>>,
    /// 建面板时的作用域;[`body`] 的表面层级在这里建。
    owner: Owner,
    level: Stored<Option<Memo<u8>>>,
}

/// 一个面板(常驻、弹层或子菜单)里行共用的状态。子部件从 context 里拿。
/// 弹层的面板不随弹层卸载:放进来的行实例不重建,一直读第一次放置时的面板。
#[derive(Clone)]
pub(crate) struct Panel(Rc<PanelState>);

impl PartialEq for Panel {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// 键盘移动高亮的方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Previous,
    Next,
    First,
    Last,
}

impl Panel {
    /// `menu` 为 `None` 是常驻面板。在持有整个面板的作用域里调用。
    pub fn new(menu: Option<Menu>, multiple: Prop<bool>) -> Self {
        let kind = menu.as_ref().map_or(Kind::Menu, |menu| menu.kind);
        Self::build(kind, menu, multiple)
    }

    /// 常在页面上、焦点在别处的列表(命令菜单)。
    pub fn command() -> Self {
        Self::build(Kind::Command, None, Prop::from(false))
    }

    fn build(kind: Kind, menu: Option<Menu>, multiple: Prop<bool>) -> Self {
        let group = group();
        let panel = Panel(Rc::new(PanelState {
            menu,
            kind,
            multiple,
            highlight: highlight(group.clone()).over_selected(),
            ring: highlight(group.clone()).over_selected(),
            group,
            rows: stored(BTreeMap::new()),
            next: stored(0),
            focused: signal(None),
            pointed: stored(None),
            sub: stored(None),
            sub_open: signal(false),
            search: stored(None),
            searching: signal(false),
            search_ref: element_ref(),
            search_focused: signal(false),
            typeahead: Typeahead::new(),
            viewport: element_ref(),
            offset: stored((0.0, 0.0)),
            height: signal(0.0),
            seen: stored(Vec::new()),
            owner: Owner::current(),
            level: stored(None),
        }));
        panel.bind_keys();
        panel.watch();
        panel
    }

    fn menu(&self) -> Option<Menu> {
        self.0.menu.clone()
    }

    fn kind(&self) -> Kind {
        self.0.kind
    }

    /// 键盘焦点环:常驻面板和选择器的弹层画。
    fn ringed(&self) -> bool {
        (self.0.menu.is_none() && self.kind() == Kind::Menu) || self.kind() == Kind::Select
    }

    /// 行与高亮共用的几何。
    pub fn group(&self) -> &Group {
        &self.0.group
    }

    pub fn highlight(&self) -> &Highlight {
        &self.0.highlight
    }

    /// 高亮行的节点,给 `aria-activedescendant`。
    pub fn lit_node(&self) -> Option<ElementRef> {
        let id = self.0.highlight.active()?;
        self.row(id).map(|row| row.node)
    }

    /// 键盘高亮行在屏幕上排第几;高亮归指针或没有高亮时为 `None`。
    pub fn lit_by_keyboard(&self) -> Option<usize> {
        if !self.0.highlight.by_keyboard() {
            return None;
        }
        let id = self.0.highlight.active()?;
        self.order().iter().position(|&row| row == id)
    }

    /// 触发高亮行;没有高亮时什么也不做。
    pub fn activate_lit(&self) {
        if let Some(id) = self.0.highlight.active() {
            self.activate(id);
        }
    }

    fn row(&self, id: usize) -> Option<Row> {
        self.0.rows.with(|rows| rows.get(&id).cloned())
    }

    /// 按屏幕位置排好的行 id(只含量到位置的行)。
    fn order(&self) -> Vec<usize> {
        let mut rows: Vec<(usize, Rect)> = self
            .0
            .group
            .rects
            .with(|rects| rects.iter().map(|(id, rect)| (*id, *rect)).collect());
        rows.sort_by(|a, b| a.1.y.total_cmp(&b.1.y).then(a.1.x.total_cmp(&b.1.x)));
        rows.into_iter().map(|(id, _)| id).collect()
    }

    fn enabled(&self) -> Vec<usize> {
        let mut ids = self.order();
        ids.retain(|&id| !self.0.group.disabled(id));
        ids
    }

    fn checked(&self, id: usize) -> bool {
        self.row(id)
            .is_some_and(|row| row.checked.get() == Some(true))
    }

    /// 常驻面板唯一的 Tab 停靠点。
    fn tab_stop(&self) -> Option<usize> {
        let ids = self.enabled();
        self.0
            .focused
            .get()
            .filter(|id| ids.contains(id))
            .or_else(|| ids.iter().copied().find(|&id| self.checked(id)))
            .or_else(|| ids.first().copied())
    }

    /// 弹层卸载:清掉这次打开的状态。行的位置不能留到下次,不然新弹层还没摆出来
    /// 就按旧位置移焦点,焦点落空。
    fn reset(&self) {
        let state = &*self.0;
        // 整个组件一起销毁时信号已经没了
        if state.group.rects.try_get().is_none() {
            return;
        }
        state.group.rects.set(BTreeMap::new());
        state.highlight.set(None);
        state.ring.set(None);
        state.focused.set(None);
        state.pointed.replace(None);
        state.sub.replace(None);
        state.sub_open.set(false);
        state.search_focused.set(false);
        state.offset.replace((0.0, 0.0));
        state.height.set(0.0);
        state.seen.with(Vec::clear);
    }

    /// 面板级的副作用:打开时移焦点、记下高度。
    fn watch(&self) {
        let panel = self.clone();
        effect(move || {
            let bottom = panel.0.group.rects.with(|rects| {
                rects
                    .values()
                    .map(|rect| rect.y + rect.height)
                    .reduce(f32::max)
            });
            if let Some(bottom) = bottom {
                panel.0.height.set(bottom + PADDING);
            }
        });
        if self.kind().virtual_focus() {
            self.watch_virtual();
            return;
        }
        let Some(menu) = self.menu() else { return };
        if menu.kind == Kind::Select {
            // 关闭开始时高亮与焦点环立即撤掉,由面板淡出盖住
            let (panel, open) = (self.clone(), menu.open);
            effect(move || {
                if !open.get() {
                    untracked(|| {
                        panel.0.highlight.set(None);
                        panel.0.ring.set(None);
                    });
                }
            });
        }
        let panel = self.clone();
        effect(move || {
            let Some(target) = menu.pending.get() else {
                return;
            };
            if !menu.open.get() {
                return;
            }
            let measured = panel.0.group.rects.with(|rects| rects.len());
            let searching = panel.0.searching.get();
            untracked(|| {
                let auto_search = searching
                    && panel
                        .0
                        .search
                        .with(|s| s.as_ref().is_some_and(|s| s.auto_focus));
                if target == Target::None {
                    menu.pending.set(None);
                } else if auto_search {
                    // 输入框在这一帧才建出来
                    menu.pending.set(None);
                    let input = panel.0.search_ref;
                    request_animation_frame(move |_| input.focus());
                } else if measured > 0 && measured == panel.0.rows.with(|rows| rows.len()) {
                    menu.pending.set(None);
                    let ids = panel.enabled();
                    // 选择器打开时落在已选行
                    let checked = (menu.kind == Kind::Select)
                        .then(|| ids.iter().find(|&&id| panel.checked(id)))
                        .flatten();
                    let id = checked.or(match target {
                        Target::Last => ids.last(),
                        _ => ids.first(),
                    });
                    if let Some(&id) = id {
                        panel.focus_row(id);
                    }
                }
            });
        });
    }

    /// 虚拟焦点面板:行集合变了就回到首行(或清掉高亮)并滚回顶部,打开时按
    /// [`Menu::aim`] 指的位置高亮。
    fn watch_virtual(&self) {
        let panel = self.clone();
        effect(move || {
            let order = panel.order();
            let target = panel.0.menu.as_ref().and_then(|menu| menu.pending.get());
            untracked(|| {
                // 还有行没量到位置
                if order.len() != panel.0.rows.with(|rows| rows.len()) {
                    return;
                }
                let changed = panel.0.seen.with(|seen| {
                    let changed = *seen != order;
                    seen.clone_from(&order);
                    changed
                });
                if !changed && (target.is_none() || order.is_empty()) {
                    return;
                }
                if let Some(menu) = &panel.0.menu
                    && !order.is_empty()
                {
                    menu.pending.set(None);
                }
                if changed {
                    // 过滤当帧直接到位,不从旧行滑过来
                    panel.0.highlight.lift();
                    panel.0.viewport.scroll_to(point(px(0.0), px(0.0)), false);
                }
                let ids = panel.enabled();
                let first = panel.0.menu.as_ref().is_none_or(|menu| menu.auto_first.get());
                let pick = match target {
                    Some(Target::Last) => ids.last(),
                    Some(Target::First) => ids.first(),
                    _ if first => ids.first(),
                    _ => None,
                }
                .copied();
                panel.0.highlight.set(pick);
                if target == Some(Target::Last)
                    && let Some(id) = pick
                {
                    panel.reveal(id);
                }
            });
        });
    }

    fn focus_row(&self, id: usize) {
        let Some(row) = self.row(id) else { return };
        if !self.kind().virtual_focus() {
            self.0.pointed.replace(None);
            self.0.focused.set(Some(id));
        }
        self.0.highlight.set(Some(id));
        self.reveal(id);
        if !self.kind().virtual_focus() {
            row.node.focus_in_place();
        }
    }

    /// 让行停在滚动渐隐区之外。
    fn reveal(&self, id: usize) {
        let Some(rect) = self.0.group.rect(id) else {
            return;
        };
        let (offset, height) = self.0.offset.get();
        if height <= 0.0 {
            return;
        }
        // 命令菜单把目标行滚到中央、与高亮一起动;其余就近露出
        let centered = self.kind() == Kind::Command;
        let next = if centered {
            if self.enabled().first() == Some(&id) {
                0.0
            } else {
                (rect.y + (rect.height - height) / 2.0).max(0.0)
            }
        } else if rect.y - FADE < offset {
            (rect.y - FADE).max(0.0)
        } else if rect.y + rect.height + FADE > offset + height {
            rect.y + rect.height + FADE - height
        } else {
            return;
        };
        self.0
            .viewport
            .scroll_to(point(px(0.0), px(next)), centered && !reduced_motion());
    }

    fn focus_search(&self) {
        self.0.highlight.set(None);
        self.0.focused.set(None);
        self.0.viewport.scroll_to(point(px(0.0), px(0.0)), false);
        self.0.search_ref.focus();
    }

    /// 键盘当前所在:亮着的行,否则聚焦的行。
    fn current(&self) -> Option<usize> {
        self.0
            .highlight
            .active()
            .or_else(|| self.0.focused.get_untracked())
    }

    /// 键盘移动高亮。组合框越过两端停在输入框,命令菜单首尾相接。
    pub fn step(&self, by: Step) {
        let ids = self.enabled();
        if ids.is_empty() {
            return;
        }
        let at = self
            .current()
            .and_then(|current| ids.iter().position(|&id| id == current));
        let last = ids.len() - 1;
        let next = match (by, at) {
            (Step::First, _) | (Step::Next, None) => Some(0),
            (Step::Last, _) | (Step::Previous, None) => Some(last),
            (Step::Next, Some(at)) if at < last => Some(at + 1),
            (Step::Previous, Some(at)) if at > 0 => Some(at - 1),
            // 选择器不循环
            (_, at) if self.kind() == Kind::Select => at,
            // 越过两端:有输入框回框里,否则绕回
            _ if self.0.searching.get_untracked() || self.kind() == Kind::Combo => None,
            (Step::Next, _) => Some(0),
            (Step::Previous, _) => Some(last),
        };
        match next {
            Some(next) => self.focus_row(ids[next]),
            None => self.focus_search(),
        }
    }

    /// 打开、换掉或关掉这个面板的子菜单。
    fn open_sub(&self, sub: Option<Menu>) {
        let old = self.0.sub.replace(sub.clone());
        if let Some(old) = old
            && sub.as_ref().is_none_or(|sub| !sub.same(&old))
        {
            old.close(Close::Quiet);
        }
        self.0.sub_open.set(sub.is_some());
    }

    fn sub_closed(&self, menu: &Menu) {
        let ours = self
            .0
            .sub
            .with(|sub| sub.as_ref().is_some_and(|sub| sub.same(menu)));
        if ours {
            self.0.sub.replace(None);
            self.0.sub_open.set(false);
        }
    }

    fn open_sub_row(&self) -> Option<usize> {
        self.0
            .sub
            .with(|sub| sub.as_ref().and_then(|sub| sub.row.get()))
    }

    /// 指针移到某行上。
    fn point_at(&self, id: usize, at: Point<Points>) {
        let state = &*self.0;
        if state.group.disabled(id) {
            return;
        }
        match self.kind() {
            // 指针指过的行在指针离开后仍是 Enter 的目标
            Kind::Command => return state.highlight.set(Some(id)),
            // 由列表自己的高亮按指针位置处理
            Kind::Combo => return,
            Kind::Menu | Kind::Select => {}
        }
        let Some(menu) = &state.menu else { return };
        if !menu.open.get_untracked() || menu.preview.get_untracked() {
            return;
        }
        // 移到别的行:子菜单按安全区判断要不要关
        let sub = state.sub.with(|sub| sub.clone());
        if let Some(sub) = sub
            && sub.row.get() != Some(id)
        {
            if sub.safe.get_untracked() {
                sub.safe_move(at);
                return;
            }
            sub.close(Close::Quiet);
        }
        if state.focused.get_untracked() != Some(id) && !state.search_focused.get_untracked() {
            state.pointed.replace(Some(id));
            state.focused.set(Some(id));
            if self.kind() == Kind::Select {
                state.ring.set(None);
            }
            if let Some(row) = self.row(id) {
                row.node.focus_in_place();
            }
        }
    }

    fn focus_in(&self, id: usize) {
        self.0.focused.set(Some(id));
        if self.0.pointed.replace(None) != Some(id) {
            self.0.highlight.set(Some(id));
        }
        let keyboard = input_modality() == Some(InputModality::Keyboard);
        if self.ringed() && keyboard {
            self.0.ring.set(Some(id));
        }
    }

    fn focus_out(&self, id: usize) {
        if self.0.focused.get_untracked() != Some(id) {
            return;
        }
        self.0.focused.set(None);
        if self.0.menu.is_none() {
            self.0.ring.set(None);
            self.0.highlight.set(None);
        }
    }

    /// 打字:有搜索框时进框里,否则按标签前缀跳行。
    fn type_char(&self, typed: &str) {
        let state = &*self.0;
        if state.searching.get_untracked() {
            let search = state.search.with(|s| s.clone());
            if let Some(search) = search {
                let mut value = (search.value)().to_string();
                value.push_str(typed);
                (search.set)(value.into());
                state.search_ref.focus();
                state.highlight.set(None);
                state.focused.set(None);
            }
            return;
        }
        let ids = self.enabled();
        let at = self
            .current()
            .and_then(|current| ids.iter().position(|&id| id == current));
        let found = state.typeahead.find(typed, ids.len(), at, |at| {
            self.row(ids[at])
                .map(|row| row.label.get())
                .unwrap_or_default()
        });
        if let Some(at) = found {
            self.focus_row(ids[at]);
        }
    }

    fn erase(&self) {
        let search = self.0.search.with(|s| s.clone());
        if let Some(search) = search {
            let mut value = (search.value)().to_string();
            value.pop();
            (search.set)(value.into());
            self.focus_search();
        }
    }

    /// `→` / `←`(RTL 对调)。
    fn sideways(&self, forward: bool) {
        let sub = self
            .0
            .focused
            .get_untracked()
            .and_then(|id| self.row(id))
            .and_then(|row| row.sub);
        if forward && let Some(sub) = sub {
            sub.show(Target::First, false);
            return;
        }
        match &self.0.menu {
            None => self.step(if forward { Step::Next } else { Step::Previous }),
            Some(menu) if !forward && menu.host.is_some() => menu.close(Close::Return),
            Some(_) => {}
        }
    }

    fn bind_keys(&self) {
        let state = &*self.0;
        let focused = state.focused;
        let menu = state.menu.clone();
        let rows = computed(move || {
            focused.get().is_some() && menu.as_ref().is_none_or(|menu| menu.open.get())
        });
        let popup = state.menu.is_some();
        let panel = self.clone();
        effect(move || {
            if !rows.get() {
                return;
            }
            let rtl = layout_rtl();
            let keys = [
                ("up", Key::Step(Step::Previous)),
                ("down", Key::Step(Step::Next)),
                ("home", Key::Step(Step::First)),
                ("end", Key::Step(Step::Last)),
                ("left", Key::Side(rtl)),
                ("right", Key::Side(!rtl)),
            ];
            for (stroke, key) in keys {
                panel.bind(stroke, When::NotEditing, key);
            }
            if popup {
                for (stroke, key) in [
                    ("pageup", Key::Step(Step::First)),
                    ("pagedown", Key::Step(Step::Last)),
                    ("tab", Key::Tab(true)),
                    ("shift+tab", Key::Tab(false)),
                    ("backspace", Key::Erase),
                ] {
                    panel.bind(stroke, When::NotEditing, key);
                }
                let typing = panel.clone();
                on_key_char(
                    KeyOptions {
                        when: When::NotEditing,
                        ..Default::default()
                    },
                    move |c| typing.type_char(c),
                );
            }
        });
        if !popup {
            return;
        }
        // 匹配中的空格算输入内容
        let (panel, typing) = (self.clone(), state.typeahead.typing);
        effect(move || {
            if rows.get() && typing.get() {
                panel.bind("space", When::NotEditing, Key::Space);
            }
        });
        let (panel, editing) = (self.clone(), state.search_focused);
        effect(move || {
            if !editing.get() {
                return;
            }
            for (stroke, key) in [
                ("up", Key::Step(Step::Previous)),
                ("down", Key::Step(Step::Next)),
                ("tab", Key::Tab(true)),
                ("shift+tab", Key::Tab(false)),
                ("escape", Key::Escape),
            ] {
                panel.bind(stroke, When::Always, key);
            }
        });
    }

    fn bind(&self, stroke: &str, when: When, key: Key) {
        let panel = self.clone();
        on_key_with(
            stroke,
            KeyOptions {
                when,
                repeat: matches!(key, Key::Step(_) | Key::Erase),
                for_focus: true,
                ..Default::default()
            },
            move |_| panel.key(key),
        );
    }

    fn key(&self, key: Key) {
        let menu = self.menu();
        match key {
            Key::Step(by) if self.0.search_focused.get_untracked() => {
                // 框里按下:从两端进列表
                let ids = self.enabled();
                let id = if by == Step::Next {
                    ids.first()
                } else {
                    ids.last()
                };
                if let Some(&id) = id {
                    self.focus_row(id);
                }
            }
            Key::Step(by) => self.step(by),
            Key::Side(forward) => self.sideways(forward),
            Key::Tab(forward) => {
                if let Some(menu) = menu {
                    menu.close(Close::Tab { forward });
                }
            }
            Key::Escape => {
                if let Some(menu) = menu {
                    menu.close(Close::Return);
                }
            }
            Key::Erase => self.erase(),
            Key::Space => self.type_char(" "),
        }
    }

    /// 缝隙里的点击触发亮着的行。
    pub fn activate(&self, id: usize) {
        if let Some(row) = self.row(id) {
            (row.activate)(false);
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Key {
    Step(Step),
    Side(bool),
    Tab(bool),
    Escape,
    Erase,
    Space,
}

// ---- 面板 ----

/// 面板本体:表面、搜索框、可滚动的行列表。`children` 在这里面建出来,能拿到 [`Panel`]。
/// 调用方限定高度时,行列表在里面滚动。
pub(crate) fn body(panel: &Panel, children: Prop<Children>) -> View {
    provide_context(panel.clone());
    // 层级跟面板走,不跟挂载走:放进来的行和子菜单一直读第一次放置时的上下文
    let state = &*panel.0;
    let level = state.level.with(|level| *level).unwrap_or_else(|| {
        let level = state.owner.run(|| raise_surface(|| POPUP_OFFSET));
        state.level.replace(Some(level));
        level
    });
    provide_surface(level);
    let (searching, offset) = (state.searching, state.offset);

    let list = view().flex_col().p(px(PADDING)).gap(px(ROW_GAP));
    let gap = panel.clone();
    let mut list = state
        .highlight
        .attach(list, move |id| gap.activate(id))
        .focusable(false);
    let leaving = panel.clone();
    list = list.on_mouse_leave(move |_: &MouseEvent| {
        // 子菜单开着时高亮锁在触发行上
        if let Some(row) = leaving.open_sub_row() {
            leaving.0.highlight.set(Some(row));
        }
    });
    // 指针进入选择器的列表:高亮在指针下的行原地淡入,不从已选行滑过来
    if panel.kind() == Kind::Select {
        let entered = panel.clone();
        list = list.on_mouse_enter(move |_: &MouseEvent| {
            entered.0.highlight.lift();
            entered.0.ring.set(None);
        });
    }
    let ring = panel.ringed().then(|| {
        state.ring.follower_view().child(
            view()
                .absolute()
                .inset(px(-2.0))
                .border_1()
                .border_color(color(|p| p.focus_ring))
                .rounded(menu_radius(|r| r.focus)),
        )
    });
    let list = list
        .child(selection(panel))
        .child(
            state
                .highlight
                .follower_view()
                .bg(color(|p| p.hover))
                .rounded(menu_radius(|r| r.item)),
        )
        .child(children)
        .children(ring);

    let scrolled = panel.clone();
    let virtual_focus = panel.kind().virtual_focus();
    let viewport = scroll()
        .element_ref(&state.viewport)
        .flex_shrink_1()
        .min_h(px(0.0))
        .fading_edge_length(move || FadingEdge {
            start: px(if searching.get() { 0.0 } else { FADE }),
            end: px(FADE),
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            offset.with(|(_, height)| *height = bounds.size.height.0);
        })
        .on_scroll(move |event: &ScrollEvent| {
            offset.with(|(at, _)| *at = event.offset.y.0);
            scrolled.0.highlight.scrolled(event);
        })
        .when(virtual_focus, |scroll| scroll.focusable(false))
        .child(list);

    let field = panel.clone();
    let content = view()
        .flex_col()
        .flex_shrink_1()
        .min_h(px(0.0))
        .overflow_hidden()
        .rounded(menu_radius(|r| r.container))
        .child(when(
            move || searching.get(),
            move || search_field(&field),
        ))
        .child(viewport);

    view()
        .flex_col()
        .rounded(menu_radius(|r| r.container))
        // 焦点在输入框的弹层:按在里面不让输入框失焦
        .when(virtual_focus, |panel| panel.focusable(false))
        .bg(move || rgb(palette().surface(level.get())))
        // `shadow` 不能绑定闭包,换主题时重建阴影层
        .child(dynamic(|| {
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .rounded(menu_radius(|r| r.container))
                .shadow(box_shadows(palette().shadow(POPUP_SHADOW)))
        }))
        .child(content)
}

/// 常驻列表的本体(命令菜单):悬停高亮、滚动记账和两端渐隐。表面、分组与间距由调用方给;
/// `content` 要在提供了这个 [`Panel`] 的作用域里建。
pub(crate) fn embedded(panel: &Panel, list: View, content: AnyElement) -> Scroll {
    let state = &*panel.0;
    let offset = state.offset;
    // 指针移出后高亮留在原处,`Enter` 仍有目标
    let last = stored(None::<usize>);
    let lit = state.highlight.clone();
    effect(move || {
        if let Some(id) = lit.active() {
            last.replace(Some(id));
        }
    });
    let (gap, leaving, scrolled) = (panel.clone(), panel.clone(), panel.clone());
    let list = state
        .highlight
        .attach(list, move |id| gap.activate(id))
        .focusable(false)
        .on_mouse_leave(move |_: &MouseEvent| {
            if let Some(id) = last.get().filter(|&id| leaving.row(id).is_some()) {
                leaving.0.highlight.set(Some(id));
            }
        })
        .child(
            state
                .highlight
                .follower_view()
                .bg(color(|p| p.hover))
                .rounded(menu_radius(|r| r.item)),
        )
        .child(content);
    scroll()
        .element_ref(&state.viewport)
        .flex_1()
        .min_h(px(0.0))
        .focusable(false)
        .fading_edge_length(|| FadingEdge::both(px(FADE)))
        .on_layout(move |bounds: &Bounds<Points>| {
            offset.with(|(_, height)| *height = bounds.size.height.0);
        })
        .on_scroll(move |event: &ScrollEvent| {
            offset.with(|(at, _)| *at = event.offset.y.0);
            scrolled.0.highlight.scrolled(event);
        })
        .child(list)
}

/// 选中背景:单选一块跟着走,多选相邻的合并。
fn selection(panel: &Panel) -> impl IntoElement + use<> {
    let panel = panel.clone();
    dynamic(move || {
        let group = panel.0.group.clone();
        let rows = panel.clone();
        if !panel.0.multiple.get() {
            let closed = panel
                .menu()
                .filter(|menu| menu.kind == Kind::Select)
                .map(|menu| menu.open);
            return indicator(
                group,
                move || rows.order().into_iter().find(|&id| rows.checked(id)),
                crate::primitives::IndicatorShape::Fill,
            )
            .follower_view()
            .bg(color(|p| p.active))
            .rounded(menu_radius(|r| r.item))
            .style_when(
                move || closed.is_some_and(|open| !open.get()),
                |style| style.hidden(),
            )
            .into_element();
        }
        // 合并按相邻序号判断:另开一组,按屏幕顺序编号
        let ordinal = crate::primitives::group();
        let rects = ordinal.rects;
        let merged = Rc::new(Cell::new(None));
        let previous = stored(Vec::<usize>::new());
        let pending = merged.clone();
        let layer = merge(ordinal, move || {
            let order = rows.order();
            let changed = previous.with(|previous| {
                let changed = *previous != order;
                previous.clone_from(&order);
                changed
            });
            // 过滤或重排后直接到位
            if changed && let Some(merged) = pending.get() {
                let merged: crate::primitives::Merge = merged;
                merged.snap();
            }
            let next = order
                .iter()
                .enumerate()
                .filter_map(|(at, &id)| Some((at, rows.0.group.rect(id)?)))
                .collect();
            untracked(|| rects.set(next));
            order
                .iter()
                .enumerate()
                .filter(|&(_, &id)| rows.checked(id))
                .map(|(at, _)| at)
                .collect()
        })
        .styled(|p: &Palette| p.active, || menu_radii().merged);
        merged.set(Some(layer));
        layer.layer().into_element()
    })
}

// ---- 弹层 ----

/// [`popup`] 的摆放选项。
#[derive(Clone, Copy)]
pub(crate) struct Placing {
    pub side: Prop<Placement>,
    pub align: Prop<Align>,
    pub offset: Prop<Option<f32>>,
    pub align_offset: Prop<Option<f32>>,
    pub margin: Prop<f32>,
    pub width: Prop<Option<f32>>,
    /// `false` 时固定在 `side`,不翻转也不平移(`avoidCollisions`)。
    pub avoid_collisions: Prop<bool>,
}

impl Default for Placing {
    fn default() -> Self {
        Placing {
            side: Prop::from(Placement::Bottom),
            align: Prop::from(Align::Start),
            offset: Prop::from(None),
            align_offset: Prop::from(None),
            margin: Prop::from(0.0),
            width: Prop::from(None),
            avoid_collisions: Prop::from(true),
        }
    }
}

/// 子树里没给 `width` 的根弹层按内容定宽,最小为它和锚点宽中较大者(面包屑的步骤菜单)。
#[derive(Clone, Copy)]
pub(crate) struct ContentFit(pub f32);

/// `menu` 的弹层:打开时挂载,关闭动画播完卸载。子菜单贴着父面板的一侧。
pub(crate) fn popup(
    menu: Menu,
    multiple: Prop<bool>,
    placing: Placing,
    children: Prop<Children>,
) -> impl IntoElement {
    popup_or(menu, multiple, placing, children, None::<fn() -> Vec<AnyElement>>)
}

/// [`popup`],弹层没挂载时在原处放 `idle`,它可以放同一份 `children`。一份子节点
/// 同一时刻只能放在一处,而且在同一次提交里换位置会丢,所以有 `idle` 时两边之间隔一帧。
pub(crate) fn popup_or(
    menu: Menu,
    multiple: Prop<bool>,
    placing: Placing,
    children: Prop<Children>,
    idle: Option<impl Fn() -> Vec<AnyElement> + 'static>,
) -> impl IntoElement {
    let sub = menu.host.clone();
    let is_sub = sub.is_some();
    let fit = use_context::<ContentFit>();
    let preferred = move || match (is_sub, layout_rtl()) {
        (false, _) => placing.side.get(),
        (true, false) => Placement::Right,
        (true, true) => Placement::Left,
    };
    let side = signal(untracked(preferred));
    let kind = menu.kind;
    let available = signal(kind.max_height());
    let open = menu.open;
    let presence = presence_popup(move || open.get(), move || side.get(), Tier::Fast);
    // 父面板的表面,子菜单贴着它的两边
    let edges = sub.as_ref().map(|host| host.0.viewport);
    let mounted = presence.mounted;
    let (owner, kept) = (Owner::current(), stored(None::<Panel>));
    let build = move || {
        let anchor = menu.anchor.get();
        side.set(untracked(preferred));
        let anchor_width = signal(0.0_f32);
        // 开在指针处的弹层宽度与锚点无关
        if !is_sub && menu.point.get_untracked().is_none() {
            spawn(async move {
                if let Some(at) = anchor.measure().await {
                    anchor_width.set(at.frame.size.width.0);
                }
            });
        }
        let width = move || {
            placing.width.get().unwrap_or_else(|| {
                if is_sub {
                    SUB_WIDTH
                } else {
                    PANEL_WIDTH.max(anchor_width.get())
                }
            })
        };
        let panel = kept.with(|kept| kept.clone()).unwrap_or_else(|| {
            let panel = owner.run(|| Panel::new(Some(menu.clone()), multiple));
            kept.replace(Some(panel.clone()));
            panel
        });
        // 在放子节点之前给出去
        let shown = menu.panel;
        shown.set(Some(panel.clone()));
        let unmounted = panel.clone();
        cleanup(move || {
            shown.try_set(None);
            unmounted.reset();
        });
        let mut layers: Vec<AnyElement> = Vec::new();
        if is_sub {
            layers.push(safe_layer(&menu).into_element());
        } else if kind.virtual_focus() {
            menu.hole.set(None);
            menu.remeasure();
            layers.push(holed_shield(&menu).into_element());
        } else {
            layers.push(shield(&menu).into_element());
        }

        let (entered, left) = (menu.clone(), menu.clone());
        let content = body(&panel, children)
            .element_ref(&menu.content)
            .role(if kind.listbox() {
                AccessibilityRole::Listbox
            } else {
                AccessibilityRole::Menu
            })
            .test_id(if is_sub { "zx-submenu" } else { "zx-menu" })
            .max_h(move || -> Length { px(kind.max_height().min(available.get())).into() })
            .on_mouse_enter(move |_: &MouseEvent| entered.enter_popup())
            .on_mouse_leave(move |event: &MouseEvent| left.leave_popup(event.page_position));
        // 列表框最小与锚点同宽,内容更长时随内容
        let content = if kind.listbox() {
            content.min_w(move || -> Length {
                px(placing.width.get().unwrap_or_else(|| anchor_width.get())).into()
            })
        } else if let Some(ContentFit(min)) = fit.filter(|_| !is_sub)
            && placing.width.get_untracked().is_none()
        {
            content.min_w(move || -> Length { px(anchor_width.get().max(min)).into() })
        } else {
            content.w(move || -> Length { px(width()).into() })
        };
        let frame = presence.wrap().flex_col().child(
            view()
                .relative()
                .top(move || -> Length {
                    let fallback = if is_sub { SUB_ALIGN_OFFSET } else { 0.0 };
                    px(placing.align_offset.get().unwrap_or(fallback)).into()
                })
                .child(content),
        );

        if !placing.avoid_collisions.get_untracked() {
            layers.push(pinned(&menu, placing, preferred(), frame).into_element());
            return layers;
        }
        let (cancelled, outside, placed) = (menu.clone(), menu.clone(), menu.clone());
        let mut over = overlay()
            .placement(preferred)
            .align(move || placing.align.get())
            .offset(move || {
                let offset = placing.offset.get().unwrap_or(SIDE_OFFSET);
                // 子菜单的偏移从触发行量起,锚点用的是面板边
                px(if is_sub { offset - PADDING } else { offset })
            })
            .margin(move || px(placing.margin.get()))
            .closing(move || !open.get())
            .on_cancel(move || cancelled.close(Close::Return))
            .on_press_outside(move |_: &Point<Points>| {
                if outside.preview.get_untracked() {
                    outside.close(Close::Quiet);
                }
            })
            .on_position(move |at: &OverlayPosition| {
                side.set(at.placement);
                available.set(at.available.height.0);
                placed.placed(at.bounds);
            });
        let point = menu.point;
        over = match edges {
            Some(edges) => over.anchor_beside(&anchor, &edges),
            None if point.get_untracked().is_some() => {
                over.anchor_point(move || point.get().unwrap_or_default())
            }
            None => over.anchor(&anchor),
        };
        layers.push(over.child(frame).into_element());
        layers
    };
    let settled = signal(mounted.get_untracked());
    if idle.is_some() {
        effect(move || {
            let on = mounted.get();
            request_animation_frame(move |_| {
                settled.try_set(on);
            });
        });
    }
    dynamic(move || {
        let on = mounted.get();
        match &idle {
            Some(_) if settled.get() != on => Vec::new(),
            _ if on => untracked(&build),
            Some(idle) => untracked(idle),
            None => Vec::new(),
        }
    })
}

/// 根弹层下面的透明遮挡层:页面上别的东西不响应悬停,按在上面关菜单且不传下去。
/// 预览打开的面板不挡页面。浮层按出现顺序叠放,所以遮挡层要和面板一起直接建出来:
/// 套一层 `when` 会晚一步挂上,盖到面板上面。
fn shield(menu: &Menu) -> impl IntoElement + use<> {
    let preview = menu.preview;
    let open = menu.open;
    let (pressed, released) = (menu.clone(), menu.clone());
    let cover = overlay()
        .inset_0()
        .focusable(false)
        .accessibility_elements_hidden(true)
        .test_id("zx-menu-shield");
    let cover = if menu.point.get_untracked().is_some() {
        // 开着时别处的右键只关菜单,系统菜单也不弹
        let closed = menu.clone();
        cover.on_context_menu(move |_: &ContextMenuEvent| closed.close(Close::Return))
    } else {
        cover
    };
    cover
        .pointer_events(move || {
            if open.get() && !preview.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        })
        .on_press(move |event: &PressEvent| pressed.press_shield(event.page_position))
        // 按住 trigger 拖到外面松开
        .on_mouse_up(move |event: &MouseEvent| {
            if released.drag_armed() {
                released.press_shield_release(event.page_position);
            }
        })
}

/// 焦点在输入框的弹层的遮挡层:在锚点处挖空,输入框和它旁边的按钮照常可用。
fn holed_shield(menu: &Menu) -> impl IntoElement + use<> {
    let (open, shielded, hole) = (menu.open, menu.shielded, menu.hole);
    let piece = |place: fn(View, Rect) -> View| {
        let menu = menu.clone();
        dynamic(move || {
            let Some(rect) = hole.get() else {
                return view().hidden().into_element();
            };
            let menu = menu.clone();
            place(view().absolute(), rect)
                .focusable(false)
                .pointer_events(move || {
                    if open.get() && shielded.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .on_press(move |_: &PressEvent| menu.close(Close::Quiet))
                .into_element()
        })
    };
    overlay()
        .inset_0()
        .focusable(false)
        .accessibility_elements_hidden(true)
        .pointer_events(PointerEvents::BoxNone)
        .child(piece(|view, hole| {
            view.top(px(0.0)).left(px(0.0)).right(px(0.0)).h(px(hole.y.max(0.0)))
        }))
        .child(piece(|view, hole| {
            view.top(px(hole.y + hole.height)).left(px(0.0)).right(px(0.0)).bottom(px(0.0))
        }))
        .child(piece(|view, hole| {
            view.top(px(hole.y)).left(px(0.0)).w(px(hole.x.max(0.0))).h(px(hole.height))
        }))
        .child(piece(|view, hole| {
            view.top(px(hole.y)).left(px(hole.x + hole.width)).right(px(0.0)).h(px(hole.height))
        }))
        .test_id("zx-menu-shield")
}

/// `avoidCollisions={false}`:原生浮层总会翻转和平移,所以按锚点位置自己摆。
fn pinned(
    menu: &Menu,
    placing: Placing,
    side: Placement,
    frame: View,
) -> impl IntoElement + use<> {
    let (open, hole, cancelled) = (menu.open, menu.hole, menu.clone());
    let at = move |style: nsh_core::element::StyleRefinement| {
        let Some(rect) = hole.get() else {
            return style.opacity(0.0);
        };
        let gap = placing.offset.get().unwrap_or(SIDE_OFFSET);
        let window = window();
        match side {
            Placement::Top => style.bottom(px(window.height.0 - rect.y + gap)).left(px(rect.x)),
            Placement::Left => style.right(px(window.width.0 - rect.x + gap)).top(px(rect.y)),
            Placement::Right => style.left(px(rect.x + rect.width + gap)).top(px(rect.y)),
            _ => style.top(px(rect.y + rect.height + gap)).left(px(rect.x)),
        }
    };
    overlay()
        .inset_0()
        .focusable(false)
        .pointer_events(PointerEvents::BoxNone)
        .closing(move || !open.get())
        .on_cancel(move || cancelled.close(Close::Return))
        .child(view().absolute().style_with(at).child(frame))
}

/// 子菜单的安全区:指针赶往子菜单途中,这层接住指针,别的行不换高亮。
fn safe_layer(menu: &Menu) -> impl IntoElement + use<> {
    let safe = menu.safe;
    let moved = menu.clone();
    overlay()
        .inset_0()
        .focusable(false)
        .accessibility_elements_hidden(true)
        .pointer_events(move || {
            if safe.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        })
        .on_mouse_move(move |event: &MouseEvent| moved.safe_move(event.page_position))
}

impl Menu {
    fn press_shield(&self, at: Point<Points>) {
        let (menu, anchor) = (self.clone(), self.anchor.get());
        spawn(async move {
            let on_anchor = anchor
                .measure()
                .await
                .is_some_and(|m| measured(m.page, m.frame.size).contains(at.x.0, at.y.0));
            // 按在 trigger 上算再按一次:焦点回去
            menu.close(if on_anchor { Close::Return } else { Close::Quiet });
        });
    }

    fn press_shield_release(&self, at: Point<Points>) {
        let (menu, anchor) = (self.clone(), self.anchor.get());
        self.drag.replace(None);
        spawn(async move {
            let on_anchor = anchor
                .measure()
                .await
                .is_some_and(|m| measured(m.page, m.frame.size).contains(at.x.0, at.y.0));
            if !on_anchor {
                menu.close(Close::Quiet);
            }
        });
    }

    /// 弹层摆好后记下子菜单与触发行的位置。
    fn placed(&self, bounds: Bounds<Points>) {
        if self.host.is_none() {
            return;
        }
        let (zone, row) = (self.zone, self.anchor.get());
        zone.with(|zone| zone.sub = measured(bounds.origin, bounds.size));
        spawn(async move {
            if let Some(at) = row.measure().await {
                zone.with(|zone| zone.row = measured(at.page, at.frame.size));
            }
        });
    }

    fn enter_popup(&self) {
        if self.preview.get_untracked() {
            self.cancel_timer();
        }
        if self.host.is_some() {
            self.cancel_timer();
            if self.safe.get_untracked() {
                self.zone.with(|zone| zone.landed = true);
            }
        }
    }

    fn leave_popup(&self, at: Point<Points>) {
        if self.preview.get_untracked() && !self.quiet.get() {
            self.leave_preview(Duration::ZERO);
        }
        if self.host.is_some() && self.open.get_untracked() {
            self.guard(at, true);
        }
    }

    /// 指针离开触发行或子菜单:开启安全区。
    fn guard(&self, apex: Point<Points>, landed: bool) {
        self.zone.with(|zone| {
            zone.apex = (apex.x.0, apex.y.0);
            zone.last = None;
            zone.landed = landed;
        });
        self.safe.set(true);
    }

    fn safe_move(&self, at: Point<Points>) {
        if !self.safe.get_untracked() {
            return;
        }
        self.cancel_timer();
        let at = (at.x.0, at.y.0);
        let time = now();
        let verdict = self.zone.with(|zone| {
            let speed = zone.last.map(|(last, then)| {
                let ms = time.duration_since(then).as_secs_f32() * 1000.0;
                (at.0 - last.0).hypot(at.1 - last.1) / ms.max(1.0)
            });
            zone.last = Some((at, time));
            judge(zone.apex, at, zone.row, zone.sub, zone.landed, speed)
        });
        // 子菜单自己还开着下一级:保持
        let nested = self.zone.with(|zone| zone.sub.contains(at.0, at.1));
        match verdict {
            Verdict::Land => self.zone.with(|zone| zone.landed = true),
            Verdict::Keep => {}
            Verdict::Back => self.safe.set(false),
            Verdict::Linger => self.after(SAFE_LINGER, |menu| menu.close(Close::Quiet)),
            Verdict::Close if !nested => self.close(Close::Quiet),
            Verdict::Close => {}
        }
    }
}

fn measured(origin: Point<Points>, size: nsh_core::geometry::Size<Points>) -> Rect {
    Rect {
        x: origin.x.0,
        y: origin.y.0,
        width: size.width.0,
        height: size.height.0,
    }
}

#[derive(Default)]
struct Zone {
    /// 指针离开时的位置。
    apex: (f32, f32),
    last: Option<((f32, f32), Instant)>,
    landed: bool,
    row: Rect,
    sub: Rect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    /// 在子菜单里。
    Land,
    /// 回到触发行。
    Back,
    Keep,
    /// 在赶路的三角里:停下太久就关。
    Linger,
    Close,
}

/// craft.md D23 的安全区判断。子菜单在左侧时整体镜像。
fn judge(
    apex: (f32, f32),
    at: (f32, f32),
    row: Rect,
    sub: Rect,
    landed: bool,
    speed: Option<f32>,
) -> Verdict {
    if sub.contains(at.0, at.1) {
        return Verdict::Land;
    }
    if row.contains(at.0, at.1) {
        return Verdict::Back;
    }
    let mirrored = sub.x < row.x;
    let flip = |rect: Rect| Rect {
        x: if mirrored { -rect.x - rect.width } else { rect.x },
        ..rect
    };
    let x = |x: f32| if mirrored { -x } else { x };
    let (row, sub) = (flip(row), flip(sub));
    let (apex, at) = ((x(apex.0), apex.1), (x(at.0), at.1));
    if apex.0 <= row.x + 1.0 {
        return Verdict::Close;
    }
    let shorter = if sub.height < row.height { sub } else { row };
    if at.0 >= row.x + row.width - 1.0
        && at.0 <= sub.x + 1.0
        && at.1 >= shorter.y
        && at.1 <= shorter.y + shorter.height
    {
        return Verdict::Keep;
    }
    if landed || speed.is_some_and(|speed| speed < SAFE_SPEED) {
        return Verdict::Close;
    }
    let spread = if sub.height > row.height { 0.25 } else { 2.0 };
    let quad = [
        (apex.0 - 0.5, apex.1 - spread),
        (sub.x + 0.5, sub.y),
        (sub.x + 0.5, sub.y + sub.height),
        (apex.0 - 0.5, apex.1 + spread),
    ];
    if inside(&quad, at) {
        Verdict::Linger
    } else {
        Verdict::Close
    }
}

fn inside(polygon: &[(f32, f32)], (x, y): (f32, f32)) -> bool {
    let mut inside = false;
    let mut previous = polygon[polygon.len() - 1];
    for &(px, py) in polygon {
        if (py > y) != (previous.1 > y)
            && x < (previous.0 - px) * (y - py) / (previous.1 - py) + px
        {
            inside = !inside;
        }
        previous = (px, py);
    }
    inside
}

// ---- 搜索框 ----

fn search_field(panel: &Panel) -> impl IntoElement + use<> {
    let state = &*panel.0;
    let (input_ref, focused) = (state.search_ref, state.search_focused);
    let Some(search) = state.search.with(|s| s.clone()) else {
        return view();
    };
    let hovered = signal(false);
    let (value, set) = (search.value.clone(), search.set.clone());
    let stroke = stroke_scope();
    effect(move || {
        fade(
            &stroke,
            if focused.get() { 2.0 } else { STROKE_WIDTH },
            Tier::Fast,
        );
    });
    let editor = input()
        .element_ref(&input_ref)
        .flex_1()
        .min_w(px(0.0))
        .h(move || -> Length { px(sizes(None).body.line_height + 4.0).into() })
        .value(move || value().to_string())
        .placeholder(move || search.placeholder.get().to_string())
        .auto_correct(false)
        .auto_capitalize(AutoCapitalize::None)
        .text_color(color(|p| p.foreground))
        .placeholder_color(move || Hsla::from(rgba(palette().muted_foreground)))
        .label(SharedString::from("Search"))
        .role(AccessibilityRole::Search)
        .test_id("zx-menu-search")
        .on_change(move |text: &str| set(SharedString::from(text.to_owned())))
        .on_focus(move || {
            focused.set(true);
        })
        .on_blur(move || focused.set(false));
    let band = view()
        .relative()
        .flex_row()
        .items_center()
        .focusable(false)
        .h(move || -> Length { px(sizes(None).control + 2.0 * PADDING).into() })
        .px(move || -> Length {
            px(match current_size() {
                Size::Default => 12.0,
                Size::Compact => 10.0,
            })
            .into()
        })
        .gap(move || -> Length { px(row_spacing(current_size()).1).into() })
        .text_color(move || {
            rgb(if focused.get() || hovered.get() {
                palette().foreground
            } else {
                palette().muted_foreground
            })
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press(move |_: &PressEvent| input_ref.focus())
        .child(color_transition(
            view()
                .absolute()
                .inset(px(PADDING))
                .pointer_events(PointerEvents::None)
                .rounded(menu_radius(|r| r.item))
                .bg(move || {
                    rgb(if hovered.get() && !focused.get() {
                        palette().hover
                    } else {
                        0
                    })
                }),
        ))
        .child(glyph(Glyph::Search))
        .child(typed(editor, TextRole::Body, Weight::NORMAL));
    view()
        .flex_col()
        .flex_shrink_0()
        .child(band)
        .child(
            view()
                .h(px(1.0))
                .bg(move || rgb(faded(palette().border, 0.6))),
        )
}

/// 在面板里登记搜索框,由面板画在顶部。`value` 读当前查询,`set` 写回。
pub(crate) fn register_search(
    value: impl Fn() -> SharedString + 'static,
    set: impl Fn(SharedString) + 'static,
    placeholder: Prop<SharedString>,
    auto_focus: bool,
) {
    let Some(panel) = use_context::<Panel>() else {
        return;
    };
    panel.0.search.replace(Some(Search {
        value: Rc::new(value),
        set: Rc::new(set),
        placeholder,
        auto_focus,
    }));
    let (searching, search) = (panel.0.searching, panel.0.search);
    searching.set(true);
    cleanup(move || {
        search.try_with(|s| s.take());
        if searching.try_get().is_some() {
            searching.set(false);
        }
    });
}

/// 无结果时提示占的高度:面板保持最后一次有结果时的高度。
pub(crate) fn empty_height() -> impl Fn() -> f32 + Copy + 'static {
    let height = use_context::<Panel>().map(|panel| panel.0.height);
    let kept = height.map_or(0.0, |height| height.get_untracked());
    move || (kept - 2.0 * PADDING).max(0.0)
}

// ---- 行 ----

/// 放进 context 后,子树里的单选行不画勾(选中只靠常驻底色和字重),内距按高度对称。
/// 取色器的格式菜单用。
#[derive(Clone, Copy)]
pub(crate) struct PlainRows;

/// [`row`] 的内容。
pub(crate) struct RowConfig {
    pub label: Prop<SharedString>,
    pub icon: Prop<Option<Slot>>,
    /// 24 网格的图标路径,用在图标要在别处再画一遍的地方(选择器的字段)。空则没有。
    pub glyph: Prop<SharedString>,
    pub leading: Prop<Option<Slot>>,
    pub disabled: Prop<bool>,
    pub destructive: Prop<bool>,
    pub checked: Prop<Option<bool>>,
    pub shortcut: Prop<Keys>,
    pub close_on_click: Prop<Option<bool>>,
    pub sub: Option<Menu>,
    pub on_select: Rc<dyn Fn()>,
    /// 代替标签文字的内容;`label` 仍作可访问名称。
    pub body: Option<AnyElement>,
    /// 行尾内容,参数是这一行是否高亮。
    pub trailing: Option<Box<dyn FnOnce(Memo<bool>) -> AnyElement>>,
}

/// 面板里的一行。动作行、单选行、复选行和子菜单触发行都是它。
pub(crate) fn row(config: RowConfig) -> View {
    let Some(panel) = use_context::<Panel>() else {
        return view();
    };
    let RowConfig {
        label,
        icon,
        glyph: path,
        leading,
        disabled,
        destructive,
        checked,
        shortcut,
        close_on_click,
        sub,
        on_select,
        body,
        trailing,
    } = config;
    let state = panel.0.clone();
    let id = state.next.with(|next| {
        *next += 1;
        *next
    });
    let item = state.group.item(
        id,
        move || disabled.get(),
        move || checked.get() == Some(true),
    );
    let node = item.node();
    if let Some(sub) = &sub {
        sub.set_anchor(node);
        sub.row.replace(Some(id));
    }

    let kind = panel.kind();
    let listbox = kind.listbox();
    let plain = use_context::<PlainRows>().is_some();
    let activate: Rc<dyn Fn(bool)> = {
        let (menu, multiple, sub) = (panel.menu(), state.multiple, sub.clone());
        Rc::new(move |keyboard| {
            if disabled.get_untracked() || menu.as_ref().is_some_and(|m| !m.open.get_untracked()) {
                return;
            }
            if let Some(sub) = &sub {
                sub.show(if keyboard { Target::First } else { Target::None }, false);
                return;
            }
            on_select();
            let close = close_on_click
                .get_untracked()
                .unwrap_or_else(|| !(multiple.get_untracked() && checked.get_untracked().is_some()));
            if close && let Some(menu) = &menu {
                if menu.kind == Kind::Select {
                    menu.after(SELECT_LINGER, |menu| menu.close(Close::Select));
                } else {
                    menu.close(Close::Select);
                }
            }
        })
    };
    state.rows.with(|rows| {
        rows.insert(
            id,
            Row {
                node,
                label,
                checked,
                activate: activate.clone(),
                sub: sub.clone(),
            },
        )
    });
    {
        let panel = panel.clone();
        cleanup(move || {
            let state = &*panel.0;
            if state.rows.try_with(|rows| rows.remove(&id)).is_none() {
                return;
            }
            // 聚焦的行被删掉(过滤、新建之后):焦点别丢出菜单
            if state.focused.try_get() == Some(Some(id))
                && state.menu.as_ref().is_some_and(|m| m.open.get_untracked())
            {
                state.focused.set(None);
                let panel = panel.clone();
                request_animation_frame(move |_| {
                    // 整个菜单一起卸掉时(选中后外层重建了触发器),状态已经释放
                    match panel.0.searching.try_get() {
                        Some(true) => panel.focus_search(),
                        Some(false) => {
                            if let Some(&first) = panel.enabled().first() {
                                panel.focus_row(first);
                            }
                        }
                        None => {}
                    }
                });
            }
        });
    }

    let lit = {
        let highlight = state.highlight.clone();
        computed(move || highlight.active() == Some(id))
    };
    let expanded = sub.as_ref().map(|sub| sub.open);
    let hot = computed(move || {
        lit.get() || checked.get() == Some(true) || expanded.is_some_and(|open| open.get())
    });
    let stroke = stroke_scope();
    effect(move || {
        fade(
            &stroke,
            if hot.get() { 2.0 } else { STROKE_WIDTH },
            Tier::Fast,
        );
    });

    let virtual_focus = kind.virtual_focus();
    let inline = state.menu.is_none() && kind == Kind::Menu;
    let stop = {
        let panel = panel.clone();
        computed(move || !inline || panel.tab_stop() == Some(id))
    };
    let (focus, blur, over, entered, left, press) = (
        panel.clone(),
        panel.clone(),
        panel.clone(),
        sub.clone(),
        sub.clone(),
        activate.clone(),
    );
    let multiple = state.multiple;
    let dragged = (panel.menu(), activate);
    let mac = shortcut_mac();
    let caps = computed(move || group_caps(&shortcut.get(), mac()));
    let is_sub = sub.is_some();

    let root = item.attach(view());
    let mut root = color_transition(typed(root, TextRole::Body, Weight::NORMAL))
        .relative()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .h(move || -> Length { px(sizes(None).control).into() })
        .px(move || -> Length { px(row_spacing(current_size()).0).into() })
        .gap(move || -> Length { px(row_spacing(current_size()).1).into() })
        .rounded(menu_radius(|r| r.item))
        .text_color(move || {
            let palette = palette();
            rgb(if destructive.get() {
                faded(palette.destructive, if lit.get() { 1.0 } else { 0.8 })
            } else if hot.get() {
                palette.foreground
            } else {
                palette.muted_foreground
            })
        })
        .opacity(move || if disabled.get() { DIMMED } else { 1.0 })
        .role(move || match checked.get() {
            _ if listbox => AccessibilityRole::Option,
            None => AccessibilityRole::Menuitem,
            Some(_) if multiple.get() => AccessibilityRole::MenuItemCheckbox,
            Some(_) => AccessibilityRole::MenuItemRadio,
        })
        .accessibility_state(move || AccessibilityState {
            selected: match kind {
                // 命令菜单没有选中值,选中态跟着高亮走
                Kind::Command => lit.get(),
                _ => listbox && checked.get() == Some(true),
            },
            checked: checked
                .get()
                .filter(|_| !listbox)
                .map(|on| if on { Checked::True } else { Checked::False }),
            expanded: expanded.map(|open| open.get()),
            has_popup: is_sub,
            disabled: disabled.get(),
            ..AccessibilityState::default()
        })
        .label(move || label.get())
        .disabled(move || disabled.get())
        .focusable(move || !virtual_focus && stop.get() && !disabled.get());
    root = root
        .on_focus(move || focus.focus_in(id))
        .on_blur(move || blur.focus_out(id))
        .on_mouse_move(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                over.point_at(id, event.page_position);
            }
        })
        .on_press(move |event: &PressEvent| press(event.clicks == 0))
        .on_mouse_up(move |event: &MouseEvent| {
            if let (Some(menu), activate) = &dragged
                && menu.drag_picks(event.page_position.y.0, checked.get_untracked() == Some(true))
            {
                menu.drag.replace(None);
                activate(false);
            }
        });
    if let Some(sub) = entered {
        root = root.on_mouse_enter(move |event: &MouseEvent| {
            if event.pointer_type == PointerType::Touch || disabled.get_untracked() {
                return;
            }
            sub.safe.set(false);
            if !sub.open.get_untracked() {
                sub.after(SUB_OPEN_DELAY, |sub| sub.show(Target::None, false));
            } else {
                sub.cancel_timer();
            }
        });
    }
    if let Some(sub) = left {
        root = root.on_mouse_leave(move |event: &MouseEvent| {
            if event.pointer_type == PointerType::Touch {
                return;
            }
            if sub.open.get_untracked() {
                sub.guard(event.page_position, false);
            } else {
                sub.cancel_timer();
            }
        });
    }

    if leading.get_untracked().is_some() {
        // 这里的点击只属于它,不触发行
        root = root.child(
            view()
                .flex_shrink_0()
                .focusable(false)
                .on_press(|_: &PressEvent| {})
                .child(leading.place(|slot| slot)),
        );
    }
    root = root
        .child(when(
            move || icon.get().is_some(),
            move || {
                view()
                    .flex_shrink_0()
                    .accessibility_elements_hidden(true)
                    .child(icon.place(|slot| slot))
            },
        ))
        .child(when(
            move || path.with(|path| !path.is_empty()),
            move || {
                view()
                    .flex_shrink_0()
                    .accessibility_elements_hidden(true)
                    .child(path_glyph(move || path.get()))
            },
        ));
    root = match body {
        Some(body) => root.child(
            view()
                .flex_1()
                .flex_row()
                .min_w(px(0.0))
                .child(body),
        ),
        None => root.child(
            text(move || label.get())
                // 列表框的宽度随内容,标签要按自己的宽度参与计算
                .when(listbox, |label| label.flex_auto())
                .when(!listbox, |label| label.flex_1())
                .min_w(px(0.0))
                .truncate()
                .style_when(
                    move || !listbox && checked.get() == Some(true),
                    |style| {
                        let weight = Weight::SEMIBOLD;
                        style
                            .font_weight(FontWeight(weight.wght as u16))
                            .font_variation_settings(SharedString::from(format!(
                                "\"opsz\" {}",
                                weight.opsz
                            )))
                    },
                ),
        ),
    };
    root = root
        .child(when(
            move || !caps.with(Vec::is_empty),
            move || {
                view()
                    .flex_shrink_0()
                    .accessibility_elements_hidden(true)
                    .child(keycaps(move || caps.get(), || KbdTone::Default))
            },
        ))
        .child(when(
            move || !plain && checked.get().is_some(),
            move || check(checked),
        ))
        .children(trailing.map(|trailing| trailing(lit)));
    if is_sub {
        root = root.child(
            view()
                .flex_shrink_0()
                .style_when(layout_rtl, |style| style.scale_x(-1.0))
                .child(glyph(Glyph::ChevronRight)),
        );
    }
    root
}

/// 行尾的勾:选中时描出来,取消时收回。首次渲染直接到位。
fn check(checked: Prop<Option<bool>>) -> impl IntoElement {
    let on = computed(move || checked.get() == Some(true));
    let initial = on.get_untracked();
    let offset = animated_value(if initial { 0.0 } else { CHECK_LENGTH });
    let opacity = animated_value(if initial { 1.0 } else { 0.0 });
    let side = move || sizes(None).icon;
    let drawn = canvas(move || {
        let scale = side() / 24.0;
        Painter::new()
            .scale(scale, scale)
            .stroke_style_from_view(SvgPaint::CurrentColor)
            .line_cap(LineCap::Round)
            .line_join(LineJoin::Round)
            .line_width(2.0)
            .line_dash(&[px(CHECK_LENGTH), px(CHECK_LENGTH)])
            .line_dash_offset(&offset)
            .stroke_svg("M4 12L9 17L20 6")
    })
    .size(move || -> Length { px(side()).into() })
    .flex_shrink_0()
    .bind_opacity(&opacity)
    .text_color(color(|p| p.foreground));
    effect(move || {
        if on.get() {
            fade(&opacity, 1.0, Tier::Fast);
            fade(&offset, 0.0, Tier::Fast);
        } else {
            fade(&offset, CHECK_LENGTH, Tier::Fast);
            fade(&opacity, 0.0, Tier::Fast);
        }
    });
    drawn
}

/// The props of [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuItemProps {
    /// Stable, unique id of the row.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Row text, also used for typeahead and as the accessible name.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Icon before the label.
    pub icon: Prop<Option<Slot>>,
    /// Passing it, even false, makes the row selectable (radio, or checkbox inside a multiple
    /// panel). Leave unset for an action row.
    pub checked: Prop<Option<bool>>,
    /// Greys the row out; highlight, arrows and typeahead skip it.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Draws the row in the destructive color.
    #[prop(default)]
    pub destructive: Prop<bool>,
    /// Whether activating the row closes the menu. Checkbox rows default to false.
    pub close_on_click: Prop<Option<bool>>,
    /// Control before the icon, such as a drag handle. Its clicks do not activate the row.
    pub leading: Prop<Option<Slot>>,
    /// Key caps at the row's end. Display only; bind the keys yourself.
    #[prop(default)]
    pub shortcut: Prop<Keys>,
}

/// The events of a [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuItemEvent {
    /// The row was activated.
    Select,
}

/// One row of a menu panel.
#[component]
pub fn MenuItem(props: MenuItemProps, cx: Scope<MenuItemEvent>) -> impl IntoElement {
    row(RowConfig {
        label: props.label,
        icon: props.icon,
        glyph: Prop::default(),
        leading: props.leading,
        disabled: props.disabled,
        destructive: props.destructive,
        checked: props.checked,
        shortcut: props.shortcut,
        close_on_click: props.close_on_click,
        sub: None,
        on_select: Rc::new(move || cx.emit(MenuItemEvent::Select)),
        body: None,
        trailing: None,
    })
}

#[cfg(test)]
mod tests {
    use super::{Verdict, judge};
    use crate::primitives::Rect;

    const ROW: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 36.0,
    };
    const SUB: Rect = Rect {
        x: 106.0,
        y: -4.0,
        width: 100.0,
        height: 120.0,
    };

    #[test]
    fn heading_for_the_submenu_keeps_it_and_leaving_closes_it() {
        let apex = (60.0, 36.0);
        // 斜向赶往子菜单下半部
        assert_eq!(
            judge(apex, (80.0, 50.0), ROW, SUB, false, Some(1.0)),
            Verdict::Linger
        );
        // 停下了
        assert_eq!(
            judge(apex, (80.0, 50.0), ROW, SUB, false, Some(0.0)),
            Verdict::Close
        );
        // 直着往下走开
        assert_eq!(
            judge(apex, (60.0, 90.0), ROW, SUB, false, Some(1.0)),
            Verdict::Close
        );
        assert_eq!(judge(apex, (150.0, 60.0), ROW, SUB, false, None), Verdict::Land);
    }

    #[test]
    fn the_safe_area_mirrors_for_a_submenu_on_the_left() {
        let left = Rect { x: -106.0, ..SUB };
        assert_eq!(
            judge((40.0, 36.0), (20.0, 50.0), ROW, left, false, Some(1.0)),
            Verdict::Linger
        );
    }
}
