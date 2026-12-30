//! 多选时,相邻选中项的背景连成一块。算法同 `packages/ui-core/src/primitives/merge.ts`:
//! 中间一行选中后两段合并,上下两半向该行中线靠拢、内角拉直,到位后换成一整块;
//! 取消中间一行则反过来从中线分开。
//!
//! 高度走 layout animation,纵向位置走弹簧;圆角没有动画值可绑(nsh-core
//! `animation/ops.rs` 的 `AnimationProp`),用只过渡 `border-radius` 的 CSS 过渡。

use std::collections::{BTreeMap, BTreeSet};

use nsh_core::prelude::*;

use super::group::{Follower, Group, Rect};
use super::motion::Tier;
use crate::theme::{color, radii, reduced_motion};
use crate::tokens::{self, Palette};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Block {
    id: u64,
    rect: Rect,
    /// 上、下两端是否圆角;合并和分开时靠近接缝的一端拉直。
    top: bool,
    bottom: bool,
    slide: bool,
    visible: bool,
    /// 合并中的下半块:到位后把结果交给这个 id 的块。
    joins: Option<u64>,
}

impl Block {
    fn whole(id: u64, rect: Rect, slide: bool) -> Self {
        Self {
            id,
            rect,
            top: true,
            bottom: true,
            slide,
            visible: true,
            joins: None,
        }
    }

    /// `whole` 从 `middle` 处切开的上下两半。
    fn halves(upper: u64, lower: u64, whole: Rect, middle: f32, slide: bool) -> [Self; 2] {
        let top = Rect {
            height: middle - whole.y,
            ..whole
        };
        let bottom = Rect {
            y: middle,
            height: whole.y + whole.height - middle,
            ..whole
        };
        [
            Self {
                bottom: false,
                ..Self::whole(upper, top, slide)
            },
            Self {
                top: false,
                ..Self::whole(lower, bottom, slide)
            },
        ]
    }
}

#[derive(Clone, Copy)]
struct Run {
    id: u64,
    first: usize,
    last: usize,
}

#[derive(Default)]
struct State {
    /// 每个选中行上一次所在段的 id。
    ids: BTreeMap<usize, u64>,
    runs: Vec<Run>,
    next_id: u64,
    /// 进行中的合并:留下的块 id → (被吸收的下半块 id, 中间行)。
    joins: BTreeMap<u64, (u64, usize)>,
}

#[derive(Clone, Copy)]
pub struct Merge {
    blocks: Signal<Vec<Block>>,
    state: Stored<State>,
    rects: Signal<BTreeMap<usize, Rect>>,
    fast: Signal<bool>,
    /// 下一次更新直接到位。
    snap: Stored<bool>,
    fill: fn(&Palette) -> u32,
    corner: fn() -> f32,
}

/// `selected` 返回选中项的序号,顺序不限。
pub fn merge(group: Group, selected: impl Fn() -> Vec<usize> + 'static) -> Merge {
    let merge = Merge {
        blocks: signal(Vec::new()),
        state: stored(State::default()),
        rects: group.rects,
        fast: signal(false),
        snap: stored(false),
        fill: |palette| palette.selected,
        corner: || radii().merged,
    };
    effect(move || {
        let mut indices = selected();
        indices.sort_unstable();
        indices.dedup();
        let rects = merge.rects.get();
        untracked(|| merge.update(&indices, &rects));
    });
    merge
}

/// `outer` 里恰好含两段且只隔一行时,返回它们和中间那行。
fn bridge(outer: Run, inner: &[Run]) -> Option<(Run, Run, usize)> {
    let mut inside = inner
        .iter()
        .filter(|run| run.first >= outer.first && run.last <= outer.last);
    let (upper, lower) = (*inside.next()?, *inside.next()?);
    (inside.next().is_none() && lower.first == upper.last + 2)
        .then_some((upper, lower, upper.last + 1))
}

/// 段覆盖的整块矩形。
fn span(rects: &BTreeMap<usize, Rect>, run: Run) -> Option<Rect> {
    rects
        .range(run.first..=run.last)
        .map(|(_, rect)| *rect)
        .reduce(Rect::union)
}

fn middle(rects: &BTreeMap<usize, Rect>, index: usize) -> Option<f32> {
    rects.get(&index).map(|rect| rect.y + rect.height / 2.0)
}

impl Merge {
    /// 拖选时打开:边缘走 `fast`,内角不延后,免得落后指针一行。
    pub fn set_fast(&self, fast: bool) {
        self.fast.set(fast);
    }

    /// 换掉默认的底色与外圆角。
    pub fn styled(mut self, fill: fn(&Palette) -> u32, corner: fn() -> f32) -> Self {
        self.fill = fill;
        self.corner = corner;
        self
    }

    /// 下一次更新直接到位:选项的集合或顺序变了(过滤、重排),不是选中状态变了。
    pub fn snap(self) {
        self.snap.replace(true);
    }

    /// 要放在选项和高亮层之前。
    pub fn layer(self) -> impl IntoElement {
        each(
            self.blocks,
            |block: &Block| block.id,
            move |block, _| self.block(block),
        )
    }

    fn tier(self) -> Tier {
        if self.fast.get_untracked() {
            Tier::Fast
        } else {
            Tier::Moderate
        }
    }

    fn block(self, block: ReadSignal<Block>) -> View {
        let follower = Follower::new();
        effect({
            let follower = follower.clone();
            move || {
                let current = block.get();
                untracked(|| {
                    if current.visible {
                        let tier = current.slide.then(|| self.tier());
                        let end = follower.go(current.rect, tier);
                        if let Some(survivor) = current.joins {
                            spawn(async move {
                                // 被打断时返回 false,由下一轮接手
                                if let Some(end) = end
                                    && !end.await
                                {
                                    return;
                                }
                                self.join(survivor);
                            });
                        }
                    } else if let Some(end) = follower.hide() {
                        spawn(async move {
                            if end.await {
                                self.blocks
                                    .update(|all| all.retain(|b| b.id != current.id));
                            }
                        });
                    }
                });
            }
        });
        let corner = move |round: bool| -> Length {
            px(if round { (self.corner)() } else { 0.0 }).into()
        };
        follower
            .view()
            .bg(color(self.fill))
            .rounded_t(move || corner(block.get().top))
            .rounded_b(move || corner(block.get().bottom))
            .app_class(move || {
                Some(SharedString::from(
                    if block.get().slide && !reduced_motion() {
                        "transition-[border-radius]"
                    } else {
                        "transition-none"
                    },
                ))
            })
            .ease_spring(Tier::Moderate.spring())
            .delay(move || {
                let current = block.get();
                // 合并时内角比边缘晚一拍拉直
                if (current.top && current.bottom) || self.fast.get() {
                    0.0
                } else {
                    tokens::Spring::FAST.duration.as_secs_f32() * 1000.0
                }
            })
    }

    /// 两半已经拼出整块,换成一块时画面不动。
    fn join(self, survivor: u64) {
        let joined = self.state.with(|state| {
            let (ghost, _) = state.joins.remove(&survivor)?;
            let run = *state.runs.iter().find(|run| run.id == survivor)?;
            Some((ghost, run))
        });
        let Some((ghost, run)) = joined else {
            return;
        };
        let Some(rect) = self.rects.with_untracked(|rects| span(rects, run)) else {
            return;
        };
        self.blocks.update(|blocks| {
            blocks.retain(|block| block.id != ghost);
            if let Some(block) = blocks.iter_mut().find(|block| block.id == survivor) {
                *block = Block::whole(survivor, rect, false);
            }
        });
    }

    fn update(self, indices: &[usize], rects: &BTreeMap<usize, Rect>) {
        let old = self.blocks.get_untracked();
        let still = self.snap.replace(false) || reduced_motion();
        // `seams` 非空表示要分两帧:先在接缝处摆成两半,下一帧走向各自的位置
        let (next, seams) = self.state.with(|state| {
            let previous = std::mem::take(&mut state.runs);
            let mut runs: Vec<Run> = Vec::new();
            for &index in indices.iter().filter(|index| rects.contains_key(index)) {
                match runs.last_mut() {
                    Some(run) if run.last + 1 == index => run.last = index,
                    _ => runs.push(Run {
                        id: 0,
                        first: index,
                        last: index,
                    }),
                }
            }
            // 一段沿用它第一个旧行的 id;被靠前的段占用了就换新的(分开后上段保留)
            let mut used = BTreeSet::new();
            for run in &mut runs {
                run.id = (run.first..=run.last)
                    .filter_map(|i| state.ids.get(&i).copied())
                    .find(|id| !used.contains(id))
                    .unwrap_or_else(|| {
                        state.next_id += 1;
                        state.next_id
                    });
                used.insert(run.id);
            }

            // 中间行又被取消的合并作废,留下的下半块给分出来的下段接着用
            let mut spare = BTreeMap::new();
            state.joins.retain(|&survivor, &mut (ghost, gap)| {
                let holds = !still
                    && runs
                        .iter()
                        .any(|run| run.id == survivor && gap > run.first && gap < run.last);
                if !holds {
                    spare.insert(gap, ghost);
                }
                holds
            });
            let mut splits = Vec::new();
            if !still {
                for run in &runs {
                    let Some((upper, lower, gap)) = bridge(*run, &previous) else {
                        continue;
                    };
                    let other = if run.id == upper.id {
                        lower.id
                    } else if run.id == lower.id {
                        upper.id
                    } else {
                        continue;
                    };
                    if old.iter().any(|block| block.id == other) {
                        state.joins.insert(run.id, (other, gap));
                    }
                }
                for &was in &previous {
                    let Some((upper, lower, gap)) = bridge(was, &runs) else {
                        continue;
                    };
                    let has = |id| old.iter().any(|block| block.id == id && block.visible);
                    if !has(upper.id) || has(lower.id) {
                        continue;
                    }
                    if let Some(ghost) = spare.remove(&gap) {
                        if let Some(run) = runs.iter_mut().find(|run| run.id == lower.id) {
                            run.id = ghost;
                        }
                        continue;
                    }
                    let whole = span(
                        rects,
                        Run {
                            id: 0,
                            first: upper.first,
                            last: lower.last,
                        },
                    );
                    if let (Some(whole), Some(at)) = (whole, middle(rects, gap)) {
                        splits.push(Block::halves(upper.id, lower.id, whole, at, false));
                    }
                }
            }
            state.ids = runs
                .iter()
                .flat_map(|run| (run.first..=run.last).map(|i| (i, run.id)))
                .collect();

            let mut next: Vec<Block> = Vec::new();
            for &run in &runs {
                let Some(rect) = span(rects, run) else {
                    continue;
                };
                let join = state.joins.get(&run.id).copied();
                if let Some((ghost, at)) = join.and_then(|(g, gap)| Some((g, middle(rects, gap)?)))
                {
                    let [upper, lower] = Block::halves(run.id, ghost, rect, at, true);
                    next.push(upper);
                    next.push(Block {
                        joins: Some(run.id),
                        ..lower
                    });
                    continue;
                }
                // 覆盖的行变了才滑;只是布局变了就直接到位
                let reshaped = !still
                    && previous
                        .iter()
                        .find(|was| was.id == run.id)
                        .is_none_or(|was| (was.first, was.last) != (run.first, run.last));
                let unchanged = old
                    .iter()
                    .find(|b| b.id == run.id && b.visible && b.rect == rect && b.top && b.bottom);
                next.push(match unchanged {
                    Some(block) if !reshaped => *block,
                    _ => Block::whole(run.id, rect, reshaped),
                });
            }
            state.runs = runs;

            let gone: Vec<Block> = old
                .iter()
                .filter(|block| !next.iter().any(|b| b.id == block.id))
                .map(|block| Block {
                    visible: false,
                    joins: None,
                    ..*block
                })
                .collect();
            next.extend(gone);

            let seams = (!splits.is_empty()).then(|| {
                let mut seams = next.clone();
                for half in splits.into_iter().flatten() {
                    match seams.iter_mut().find(|block| block.id == half.id) {
                        Some(block) => *block = half,
                        None => seams.push(half),
                    }
                }
                seams
            });
            (next, seams)
        });
        match seams {
            Some(seams) => {
                self.blocks.set(seams);
                // 让接缝状态先提交一帧。任务挂在本轮 effect 下,下一轮开始时自动取消
                request_animation_frame(move |_| self.blocks.set(next));
            }
            None => self.blocks.set(next),
        }
    }
}
