//! `Highlight`:一组选项共用的悬停高亮。这里是外观和命中规则,状态与绘制在 [`super::Group`]。

use gpui_kit::{Bounds, Hsla, Pixels, Point, px};

/// 项间缝隙不超过这个距离时高亮保持,点击缝隙命中亮着的项。
pub(super) const SEAM: f32 = 4.0;

/// 高亮的外观。颜色默认 `hover`,圆角默认 `radius-item`,速度固定 `fast`。
#[derive(Clone, Copy, Debug, Default)]
pub struct Highlight {
    pub(super) color: Option<Hsla>,
    pub(super) radius: Option<Pixels>,
    pub(super) follow_scroll: bool,
    pub(super) over_selected: bool,
    pub(super) glide_selected: bool,
    pub(super) stop_at_selected: bool,
    pub(super) keep_on_leave: bool,
}

impl Highlight {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = Some(radius);
        self
    }

    /// 内容在静止的指针下滚动时,高亮跟到指针下的项。只用于高亮纯粹表示悬停的地方(表格行);
    /// 菜单、下拉里高亮同时表示焦点,不要开。
    pub fn follow_scroll(mut self) -> Self {
        self.follow_scroll = true;
        self
    }

    /// 选中项也参与悬停(菜单行:在选中背景上再叠一层高亮)。高亮仍不从选中项滑出,也不滑回选中项。
    pub fn over_selected(mut self) -> Self {
        self.over_selected = true;
        self
    }

    /// 选中项和别的项一样:高亮从它滑出、也滑回它(复选、单选行照参照的做法)。
    pub fn glide_selected(mut self) -> Self {
        self.glide_selected = true;
        self
    }

    /// 指针离开容器后高亮留在原处(command menu:`Enter` 仍有目标)。
    pub fn keep_on_leave(mut self) -> Self {
        self.keep_on_leave = true;
        self
    }

    /// 两项分处选中项两侧时不滑过去,在目标项原地淡入(标签页:高亮不横穿选中项)。
    pub fn stop_at_selected(mut self) -> Self {
        self.stop_at_selected = true;
        self
    }
}

/// 一项在本帧的位置与状态,`bounds` 是窗口坐标。
#[derive(Clone, Copy, Debug)]
pub(super) struct Item {
    pub index: usize,
    pub bounds: Bounds<Pixels>,
    pub selected: bool,
    pub disabled: bool,
}

/// 指针所在的项;嵌套时取最小的那个。
pub(super) fn item_at(items: &[Item], point: Point<Pixels>) -> Option<&Item> {
    items
        .iter()
        .filter(|item| item.bounds.contains(&point))
        .min_by(|a, b| area(a.bounds).total_cmp(&area(b.bounds)))
}

fn area(bounds: Bounds<Pixels>) -> f32 {
    f32::from(bounds.size.width) * f32::from(bounds.size.height)
}

fn distance(bounds: Bounds<Pixels>, point: Point<Pixels>) -> f32 {
    let dx = (bounds.left() - point.x)
        .max(point.x - bounds.right())
        .max(px(0.));
    let dy = (bounds.top() - point.y)
        .max(point.y - bounds.bottom())
        .max(px(0.));
    f32::from(dx).hypot(f32::from(dy))
}

/// 指针在亮着的项与另一项之间的缝里时,返回亮着的项。
pub(super) fn seam(items: &[Item], active: Option<usize>, point: Point<Pixels>) -> Option<usize> {
    let active = items
        .iter()
        .find(|item| Some(item.index) == active && !item.disabled)?;
    let near = |item: &Item| {
        let d = distance(item.bounds, point);
        d > 0.0 && d <= SEAM
    };
    (near(active)
        && items
            .iter()
            .any(|item| item.index != active.index && !item.disabled && near(item)))
    .then_some(active.index)
}

/// 指针移到 `point` 时应该亮的项。禁用项不参与悬停;选中项只在 `over_selected` 时参与。
pub(super) fn hover_target(
    items: &[Item],
    active: Option<usize>,
    point: Point<Pixels>,
    over_selected: bool,
) -> Option<usize> {
    match item_at(items, point) {
        Some(item) => {
            (!item.disabled && (over_selected || !item.selected)).then_some(item.index)
        }
        None => seam(items, active, point),
    }
}
