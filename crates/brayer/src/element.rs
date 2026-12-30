//! `ZerxIcon`:可叠徽标、可播放动画的图标组件。

use std::{
    cell::Cell,
    collections::HashMap,
    convert::Infallible,
    sync::{LazyLock, Mutex},
};

use brayer::{
    icons::{AnyIcon, IconData, IconSet, IconStyle},
    ui::{Document, NodeId, RetainedComponent, Sheet, Tag, css::Property, sheet},
};

use crate::{
    Badge, BadgeTone, MotionIcon,
    badges::{AROUND, DISC},
    markup::{append, attributes, element, split},
};

/// 一个图标元素,默认 16 点见方;单色风格跟随文字颜色。
///
/// 带 `ico` 类,主题给内置图标写的尺寸、颜色与线宽同样有效。系统要求减少动态效果时保持静止。
#[derive(Clone, Debug)]
pub struct ZerxIcon {
    icon: MotionIcon,
    badge: Option<Badge>,
    tone: Option<BadgeTone>,
    label: Option<String>,
    size: Option<f32>,
    play: Option<bool>,
}

impl ZerxIcon {
    /// `ZerxLineMotion::Folder` 等常量会动,`ZerxLine::Folder` 等常量静止。
    pub fn new(icon: impl Into<MotionIcon>) -> Self {
        Self { icon: icon.into(), badge: None, tone: None, label: None, size: None, play: None }
    }

    /// 右下角的状态徽标:`ZerxBadge::Plus` 等常量。
    pub fn badge(mut self, badge: impl Into<Option<Badge>>) -> Self {
        self.badge = badge.into();
        self
    }

    /// 省略时彩色风格用徽标的颜色,其余风格用文字颜色。
    pub fn badge_tone(mut self, tone: BadgeTone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// 读屏念出的名称;省略即装饰性图标,对读屏隐藏。
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 边长;省略时由样式决定。
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// 由外层决定是否播放;省略时跟随指针与焦点。
    pub fn play(mut self, play: impl Into<Option<bool>>) -> Self {
        self.play = play.into();
        self
    }

    /// 静止的图形,连同徽标,交给只收图标的组件;名称、尺寸与播放由那个组件负责。
    ///
    /// 图标与徽标的每种组合只生成一次,留到进程结束。
    pub fn any(&self) -> AnyIcon {
        static BADGED: LazyLock<Mutex<HashMap<(usize, &'static str, BadgeTone), AnyIcon>>> = LazyLock::new(Mutex::default);

        struct Still(&'static IconData);
        impl Clone for Still {
            fn clone(&self) -> Self {
                *self
            }
        }
        impl Copy for Still {}
        impl IconSet for Still {
            fn data(self) -> &'static IconData {
                self.0
            }
        }

        let still = self.icon.still;
        let look = self.look();
        let Some(badge) = look.badge else {
            return Still(still).any();
        };
        *BADGED.lock().unwrap().entry((std::ptr::from_ref(still).addr(), badge.name, look.tone)).or_insert_with(|| {
            let (head, body) = split(still.source);
            let mut svg = format!("<svg {head}><clipPath id='zx-badge'><path clip-rule='evenodd' d='{AROUND}'/></clipPath><g clip-path='url(#zx-badge)'>{body}</g>");
            for shape in badge_shapes(badge, look.tone) {
                svg.push_str("<path");
                for (name, value) in shape {
                    svg.extend([" ", name, "='", value, "'"]);
                }
                svg.push_str("/>");
            }
            svg.push_str("</svg>");
            AnyIcon::leak(format!("{}-{}", still.name, badge.name), svg).expect("zerx-icons: 组合出的 SVG 有效")
        })
    }

    fn look(&self) -> Look {
        let tone = self.tone.unwrap_or(if self.icon.still.style == IconStyle::Color { BadgeTone::Color } else { BadgeTone::Mono });
        Look { icon: self.icon, badge: self.badge, tone }
    }
}

/// 决定有哪些子元素的全部内容。
#[derive(Clone, Copy)]
struct Look {
    icon: MotionIcon,
    badge: Option<Badge>,
    tone: BadgeTone,
}

impl PartialEq for Look {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.icon.still, other.icon.still)
            && self.icon.moving.is_some() == other.icon.moving.is_some()
            && self.badge == other.badge
            && self.tone == other.tone
    }
}

type Shape = Vec<(&'static str, &'static str)>;

fn badge_shapes(badge: Badge, tone: BadgeTone) -> Vec<Shape> {
    match tone {
        BadgeTone::Mono => vec![vec![("stroke", "none"), ("fill", "currentColor"), ("fill-rule", "evenodd"), ("d", badge.punched)]],
        BadgeTone::Color => vec![
            vec![("stroke", "none"), ("fill", badge.color), ("d", DISC)],
            vec![("stroke", "none"), ("fill", "#FFF"), ("fill-rule", "evenodd"), ("d", badge.glyph)],
        ],
    }
}

fn draw(doc: &mut Document, root: NodeId, look: Look) {
    thread_local!(static SCOPE: Cell<u32> = const { Cell::new(0) });
    let scope = SCOPE.replace(SCOPE.get().wrapping_add(1));

    let IconData { source, style, .. } = *look.icon.still;
    let (head, body) = split(look.icon.moving.unwrap_or(source));
    // 描边图标的颜色与线宽来自 <svg> 的样式,其余图标不能继承主题给 `.ico` 写的描边与填充。
    let stroked = style == IconStyle::Stroke;
    let defaults = [("fill", "#000"), ("stroke-linecap", "butt"), ("stroke-linejoin", "miter"), ("stroke", "none")];
    let paint = defaults
        .into_iter()
        .chain(attributes(head))
        .filter(|(name, _)| !matches!(*name, "xmlns" | "viewBox") && !(stroked && matches!(*name, "stroke" | "stroke-width")));
    let group = element(doc, root, "g", paint, scope);
    append(doc, group, body, scope);
    if let Some(badge) = look.badge {
        let clip = element(doc, root, "clipPath", [("id", "badge")], scope);
        element(doc, clip, "path", [("clip-rule", "evenodd"), ("d", AROUND)], scope);
        doc.set_attr(group, "clip-path", format!("url(#zx{scope}-badge)"));
        for shape in badge_shapes(badge, look.tone) {
            element(doc, root, "path", shape, scope);
        }
    }
}

/// 组件的内部状态。
pub struct State {
    icon: ZerxIcon,
    drawn: Option<Look>,
}

impl RetainedComponent for ZerxIcon {
    type Props<'a> = Self;
    type State = State;
    type Action = Infallible;

    const SHEET: Option<(&'static str, &'static Sheet)> = {
        static SHEET: Sheet = sheet!("motion.css");
        Some(("zerx-icon", &SHEET))
    };

    fn mount(doc: &mut Document, parent: NodeId, icon: Self) -> (NodeId, State) {
        let root = doc.create(Tag::Svg);
        doc.add_class(root, "ico");
        doc.set_attr(root, "viewBox", "0 0 16 16");
        doc.append(parent, root);
        (root, State { icon, drawn: None })
    }

    fn patch(_: &mut Document, _: NodeId, state: &mut State, icon: Self) {
        state.icon = icon;
    }

    fn render(doc: &mut Document, root: NodeId, state: &mut State) {
        let look = state.icon.look();
        if state.drawn != Some(look) {
            for child in doc.children(root).to_vec() {
                doc.remove(child);
            }
            draw(doc, root, look);
            state.drawn = Some(look);
        }
        match state.icon.size {
            Some(size) => doc.style(root).set(Property::Width, size).set(Property::Height, size),
            None => doc.style(root).clear(Property::Width).clear(Property::Height),
        };
        match state.icon.play {
            Some(play) => doc.set_attr(root, "data-zx-play", if play { "on" } else { "off" }),
            None => doc.remove_attr(root, "data-zx-play"),
        }
        describe(doc, root, state.icon.label.as_deref());
    }
}

/// 有名称时作为图像朗读,没有则对读屏隐藏。
pub(crate) fn describe(doc: &mut Document, root: NodeId, label: Option<&str>) {
    if let Some(label) = label {
        doc.set_attr(root, "role", "img");
        doc.set_attr(root, "aria-label", label.to_owned());
        doc.remove_attr(root, "aria-hidden");
    } else {
        doc.set_attr(root, "aria-hidden", "true");
        doc.remove_attr(root, "role");
        doc.remove_attr(root, "aria-label");
    }
}
