//! `Merge`:相邻选中项的背景连成一块(`moderate`)。
//!
//! 补选中间一行把两块接起来时,两块相对的边向这一行的中点靠拢、内角收直,接上后并成一块;
//! 取消中间一行则反过来从中点分开。其余变化是整块伸缩,新块原地淡入,消失的块原地淡出。

use gpui_kit::{App, Hsla, Pixels};
use web_time::Instant;

use super::group::Rect;
use super::highlight::SEAM;
use super::motion::{Reveal, SpringValue, Tier};

/// 合并背景的外观。颜色默认 `selected`,圆角默认 `radius-merged`。
/// 画在 [`super::Group`] 里所有 `selected` 的项上,相邻按 `index` 连续且缝隙不超过 4px 判定。
#[derive(Clone, Copy, Debug, Default)]
pub struct Merge {
    pub(super) color: Option<Hsla>,
    pub(super) radius: Option<Pixels>,
    pub(super) instant: bool,
    pub(super) fast: bool,
}

impl Merge {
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

    /// 跟手(拖选)时位置与高度走 `fast`。
    pub fn fast(mut self, fast: bool) -> Self {
        self.fast = fast;
        self
    }

    /// 独立的新块直接出现,不淡入。
    pub fn instant(mut self) -> Self {
        self.instant = true;
        self
    }
}

/// 一个背景块:上下边与上下圆角各是一个弹簧,改目标时速度不丢。
#[derive(Clone, Copy)]
pub(super) struct Block {
    pub top: SpringValue,
    pub bottom: SpringValue,
    pub radius_top: SpringValue,
    pub radius_bottom: SpringValue,
}

impl Block {
    /// 换档:从当前值与速度继续。
    fn retier(&mut self, tier: Tier, cx: &App) {
        for spring in [
            &mut self.top,
            &mut self.bottom,
            &mut self.radius_top,
            &mut self.radius_bottom,
        ] {
            let mut next = SpringValue::pixels(spring.value(), tier, cx);
            next.set_velocity(spring.velocity(), cx);
            next.set_target(spring.target(), cx);
            *spring = next;
        }
    }

    fn new(top: f32, bottom: f32, radius_top: f32, radius_bottom: f32, tier: Tier, cx: &App) -> Self {
        let edge = |value| SpringValue::pixels(value, tier, cx);
        Self {
            top: edge(top),
            bottom: edge(bottom),
            radius_top: edge(radius_top),
            radius_bottom: edge(radius_bottom),
        }
    }

    fn aim(mut self, top: f32, bottom: f32, radius_top: f32, radius_bottom: f32, cx: &App) -> Self {
        self.top.set_target(top, cx);
        self.bottom.set_target(bottom, cx);
        self.radius_top.set_target(radius_top, cx);
        self.radius_bottom.set_target(radius_bottom, cx);
        self
    }

    fn advance(&mut self, cx: &App) -> bool {
        let springs = [
            &mut self.top,
            &mut self.bottom,
            &mut self.radius_top,
            &mut self.radius_bottom,
        ];
        let mut resting = true;
        for spring in springs {
            spring.advance(cx);
            resting &= spring.is_resting();
        }
        resting
    }
}

/// 连续选中的一段。合并或拆分途中由上下两块拼成。
pub(super) struct Run {
    start: usize,
    end: usize,
    pub x: f32,
    pub width: f32,
    pub upper: Block,
    pub lower: Option<Block>,
    pub reveal: Reveal,
    /// 合并时内角先保持圆角,到这个时刻再收直,两块靠拢的中途不露出直角缺口。
    square_at: Option<Instant>,
}

impl Run {
    /// 整段当前的外框,保留各边弹簧的速度。
    fn outer(&self) -> Block {
        let last = self.lower.as_ref().unwrap_or(&self.upper);
        Block {
            top: self.upper.top,
            radius_top: self.upper.radius_top,
            bottom: last.bottom,
            radius_bottom: last.radius_bottom,
        }
    }

    fn overlaps(&self, span: &Span) -> bool {
        self.start <= span.end && self.end >= span.start
    }
}

#[derive(Clone, Copy)]
struct Span {
    start: usize,
    end: usize,
    x: f32,
    width: f32,
    top: f32,
    bottom: f32,
}

#[derive(Default)]
pub(super) struct MergeState {
    pub runs: Vec<Run>,
    spans: Vec<Span>,
    mounted: bool,
    pub instant: bool,
    pub fast: bool,
    /// 现有各块弹簧用的档位。
    applied_fast: bool,
}

impl MergeState {
    /// `selected` 按 `index` 升序;`row` 查任意一项的位置。返回是否还在运动。
    pub fn update(
        &mut self,
        selected: &[(usize, Rect)],
        row: impl Fn(usize) -> Option<Rect>,
        radius: f32,
        cx: &App,
    ) -> bool {
        self.spans.clear();
        for &(index, rect) in selected {
            let bottom = rect.y + rect.height;
            match self.spans.last_mut() {
                Some(span) if index == span.end + 1 && rect.y - span.bottom <= SEAM => {
                    span.end = index;
                    span.bottom = bottom;
                }
                _ => self.spans.push(Span {
                    start: index,
                    end: index,
                    x: rect.x,
                    width: rect.width,
                    top: rect.y,
                    bottom,
                }),
            }
        }

        if self.fast != self.applied_fast {
            self.applied_fast = self.fast;
            let tier = self.tier();
            for run in &mut self.runs {
                run.upper.retier(tier, cx);
                if let Some(lower) = run.lower.as_mut() {
                    lower.retier(tier, cx);
                }
            }
        }

        let live = || self.runs.iter().filter(|run| run.reveal.is_open());
        let unchanged = live().count() == self.spans.len()
            && live()
                .zip(&self.spans)
                .all(|(run, span)| run.start == span.start && run.end == span.end);
        if unchanged {
            self.follow_layout();
        } else {
            self.regroup(row, radius, cx);
        }
        self.mounted = true;

        let mut moving = false;
        let now = cx.background_executor().now();
        self.runs.retain_mut(|run| {
            if run.square_at.is_some_and(|at| now >= at)
                && let Some(lower) = run.lower.as_mut()
            {
                run.upper.radius_bottom.set_target(0.0, cx);
                lower.radius_top.set_target(0.0, cx);
                run.square_at = None;
            }
            let mut resting = run.upper.advance(cx) && run.square_at.is_none();
            if let Some(lower) = run.lower.as_mut() {
                resting &= lower.advance(cx);
                // 两块接上后并成一块,免得接缝处露出抗锯齿细线。
                if resting && run.upper.bottom.target() == lower.top.target() {
                    run.upper.bottom = lower.bottom;
                    run.upper.radius_bottom = lower.radius_bottom;
                    run.lower = None;
                }
            }
            run.reveal.advance(cx);
            moving |= !resting || !run.reveal.is_resting();
            !run.reveal.is_hidden()
        });
        moving
    }

    fn tier(&self) -> Tier {
        if self.fast { Tier::Fast } else { Tier::Moderate }
    }

    /// 选中项没变:布局引起的位移直接到位。
    fn follow_layout(&mut self) {
        let live = self.runs.iter_mut().filter(|run| run.reveal.is_open());
        for (run, span) in live.zip(&self.spans) {
            run.x = span.x;
            run.width = span.width;
            let top = span.top - run.upper.top.target();
            run.upper.top.shift(top);
            match run.lower.as_mut() {
                Some(lower) => {
                    run.upper.bottom.shift(top);
                    lower.top.shift(top);
                    lower.bottom.shift(span.bottom - lower.bottom.target());
                }
                None => run.upper.bottom.shift(span.bottom - run.upper.bottom.target()),
            }
        }
    }

    fn regroup(&mut self, row: impl Fn(usize) -> Option<Rect>, radius: f32, cx: &App) {
        let old = std::mem::take(&mut self.runs);
        let mut absorbed = vec![false; old.len()];
        for span in &self.spans {
            let mut over = old.iter().enumerate().filter(|(_, run)| run.overlaps(span));
            let (first, second, third) = (over.next(), over.next(), over.next());
            for (i, run) in old.iter().enumerate() {
                absorbed[i] |= run.overlaps(span);
            }
            let mid = |index: usize| row(index).map(|r| r.y + r.height / 2.0);
            let mut square_at = None;
            let (upper, lower, reveal) = match (first, second, third) {
                (None, ..) => {
                    let mut reveal = Reveal::new(!self.mounted || self.instant, Tier::Fast, cx);
                    reveal.set(true, cx);
                    let block = Block::new(span.top, span.bottom, radius, radius, self.tier(), cx);
                    (block, None, reveal)
                }
                // 两段之间只隔一行:相对的边向这一行中点靠拢。
                (Some((_, a)), Some((_, b)), None)
                    if b.start == a.end + 2 && mid(a.end + 1).is_some() =>
                {
                    let mid = mid(a.end + 1).unwrap_or(span.top);
                    let upper = a.outer().aim(span.top, mid, radius, radius, cx);
                    let lower = b.outer().aim(mid, span.bottom, radius, radius, cx);
                    square_at =
                        Some(cx.background_executor().now() + Tier::Fast.token().duration);
                    (upper, Some(lower), a.reveal)
                }
                (Some((_, a)), ..) => {
                    let mut parts = self.spans.iter().filter(|s| a.overlaps(s));
                    let split = match (parts.next(), parts.next(), parts.next()) {
                        (Some(up), Some(down), None) if down.start == up.end + 2 => {
                            mid(up.end + 1).map(|mid| (up.start == span.start, mid))
                        }
                        _ => None,
                    };
                    let outer = a.outer();
                    let block = match split {
                        // 一段从中间断开:两半从断开行的中点分开。
                        Some((true, mid)) => match a.lower {
                            Some(_) => a.upper,
                            None => Block {
                                bottom: SpringValue::pixels(mid, self.tier(), cx),
                                radius_bottom: SpringValue::pixels(0.0, self.tier(), cx),
                                ..outer
                            },
                        },
                        Some((false, mid)) => a.lower.unwrap_or_else(|| Block {
                            top: SpringValue::pixels(mid, self.tier(), cx),
                            radius_top: SpringValue::pixels(0.0, self.tier(), cx),
                            ..outer
                        }),
                        None => outer,
                    };
                    let block = block.aim(span.top, span.bottom, radius, radius, cx);
                    (block, None, a.reveal)
                }
            };
            let mut reveal = reveal;
            reveal.set(true, cx);
            self.runs.push(Run {
                start: span.start,
                end: span.end,
                x: span.x,
                width: span.width,
                upper,
                lower,
                reveal,
                square_at,
            });
        }
        for (mut run, absorbed) in old.into_iter().zip(absorbed) {
            if !absorbed {
                // 消失的块按 `moderate` 的退场时长淡出。
                if run.reveal.is_open() && run.reveal.is_resting() {
                    run.reveal = Reveal::new(true, Tier::Moderate, cx);
                }
                run.reveal.set(false, cx);
                self.runs.push(run);
            }
        }
    }
}
