// 设计规范的可执行部分:外边距、关键线、内边距、光学居中。规则与依据见 docs/icon-design.md。
import {
  area, bounds, type Box, centroid, clearance, connected, distanceBetween, gapBetween, innerRadius, type Mask, overlaps, type Point, rasterize, type Shape, shapes, silhouette,
} from "./geometry.ts";
import { type Style, STYLES, type SvgNode } from "./svg.ts";

const MARGIN = 2;
const LONG_SIDE = 20;
const SQUARE_SIDE = 18;
const MAX_AREA = 330;
/** 图形之间、图形与外框之间的最小间隙;设计目标是 2。 */
const MIN_GAP = 1.5;
/** 实底风格没有内侧描边,从外缘量内边距。 */
const MIN_FILLED_PADDING = 2;
/** 实底边缘折算成的描边宽度。 */
const EDGE = 2;
const MIN_STROKE = 1.25;
const MAX_IMBALANCE = 1;
const MAX_EYE_OFFSET = 0.5;
const MAX_OUTER_EYE_OFFSET = 1.25;
/** 视觉中心 = 重心 × 2/3 + 包围盒中心 × 1/3。 */
const MASS_WEIGHT = 2 / 3;
/** 栅格误差。 */
const TOLERANCE = 0.15;

const near = (a: number, b: number) => Math.abs(a - b) <= TOLERANCE;
const show = (value: number) => String(Math.round(value * 100) / 100);
const boxCenter = (box: Box): Point => [(box.left + box.right) / 2, (box.top + box.bottom) / 2];

function eyeCenter(mask: Mask, box: Box): Point {
  const [massX, massY] = centroid(silhouette(mask));
  const [boxX, boxY] = boxCenter(box);
  return [massX * MASS_WEIGHT + boxX * (1 - MASS_WEIGHT), massY * MASS_WEIGHT + boxY * (1 - MASS_WEIGHT)];
}

/** 返回全部问题,空数组即通过。 */
export function checkDesign(svg: Partial<Record<Style, SvgNode>>): string[] {
  const problems: string[] = [];
  const boxes = new Map<Style, Box>();
  let brokenOutline = false;
  for (const style of STYLES) {
    const root = svg[style];
    if (!root) continue;
    const list = shapes(root);
    const ink = rasterize(list);
    const box = bounds(ink);
    if (!box) {
      problems.push(`${style}: 没有画任何图形`);
      continue;
    }
    boxes.set(style, box);
    const found = [...checkOutline(ink, box), ...checkStroke(list, style)];
    if (style === "line" || style === "color") found.push(...checkGlyph(list, style));
    if (style === "line") {
      found.push(...checkGaps(list));
      brokenOutline = breaksOutline(list);
    }
    problems.push(...found.map((problem) => `${style}: ${problem}`));
  }

  if (svg.line && svg.duotone) {
    const [line, duotone] = [svg.line, svg.duotone].map((root) => rasterize(shapes(root).map((shape) => ({ ...shape, filled: false }))));
    if (line?.some((value, index) => value !== duotone?.[index])) problems.push("duotone: 线条与 line 不一致,应为 line 加一层底色");
  }

  const [reference, ...others] = boxes;
  if (!reference) return problems;
  for (const [style, box] of others) {
    const [first, expected] = reference;
    const sameHeight = near(box.top, expected.top) && near(box.bottom, expected.bottom);
    const sameWidth = near(box.left, expected.left) && near(box.right, expected.right);
    if (!sameHeight || (!sameWidth && !brokenOutline)) problems.push(`${style}: 外轮廓 ${size(box)} 与 ${first} 的 ${size(expected)} 不一致`);
  }
  return problems;
}

const size = (box: Box) => `${show(box.right - box.left)}×${show(box.bottom - box.top)}`;

function checkOutline(ink: Mask, box: Box): string[] {
  const problems: string[] = [];
  const [low, high] = [MARGIN - TOLERANCE, 24 - MARGIN + TOLERANCE];
  if (box.left < low || box.top < low || box.right > high || box.bottom > high)
    problems.push(`越出安全区,范围 x ${show(box.left)}–${show(box.right)},y ${show(box.top)}–${show(box.bottom)},应在 2–22 内`);
  const [width, height] = [box.right - box.left, box.bottom - box.top];
  const square = near(width, SQUARE_SIDE) && near(height, SQUARE_SIDE);
  if (!near(Math.max(width, height), LONG_SIDE) && !square) problems.push(`外轮廓 ${size(box)} 不在关键线上,长边应为 20,正方形应为 18×18`);
  const [x, y] = boxCenter(box);
  if (!near(x, 12) || !near(y, 12)) problems.push(`外轮廓中心在 (${show(x)}, ${show(y)}),应为 (12, 12)`);
  const outer = area(silhouette(ink));
  if (outer > MAX_AREA) problems.push(`外轮廓面积 ${show(outer)},超过 ${MAX_AREA},会显得比其他图标大`);
  const [eyeX, eyeY] = eyeCenter(ink, box);
  if (Math.max(Math.abs(eyeX - 12), Math.abs(eyeY - 12)) > MAX_OUTER_EYE_OFFSET) problems.push(`视觉中心在 (${show(eyeX)}, ${show(eyeY)}),偏离画布中心超过 ${MAX_OUTER_EYE_OFFSET}`);
  return problems;
}

function checkStroke(list: readonly Shape[], style: Style): string[] {
  // line 的线宽由 svg.ts 校验,duotone 与 line 逐格比对。
  if (style !== "color") return [];
  return list.filter(({ strokeWidth }) => strokeWidth > 0 && strokeWidth < MIN_STROKE).map(({ strokeWidth }) => `线宽 ${strokeWidth} 太细,至少 ${MIN_STROKE}`);
}

/** 主体图形在容器里的内边距、四向净空与视觉中心。与外框相连的图形属于结构,不检查。 */
function checkGlyph(list: readonly Shape[], style: "line" | "color"): string[] {
  const glyph = rasterize(list.filter(({ part }) => part === "glyph"));
  const body = rasterize(list.filter(({ part }) => part === "body"));
  const box = bounds(glyph);
  if (!box || !bounds(body)) return [];
  const problems: string[] = [];

  // 细节可能只是装饰(光盘的反光),也可能占掉一侧空间(胶片孔);居中只需对其中一种边界成立。
  let edges: Box[];
  if (style === "line") {
    if (overlaps(glyph, body)) return [];
    const structure = rasterize(list.filter(({ part }) => part !== "glyph"));
    if (overlaps(glyph, structure)) return [];
    edges = [clearance(box, structure), clearance(box, body)];
  } else {
    const outside = silhouette(body).map((value) => 1 - value);
    if (overlaps(glyph, outside)) return [];
    const padding = gapBetween(glyph, outside, MIN_FILLED_PADDING);
    if (padding === 0) return [];
    if (padding < MIN_FILLED_PADDING - TOLERANCE) problems.push(`主体图形离外缘 ${show(padding)},至少 ${MIN_FILLED_PADDING}`);

    // 只看画在主体上面、又没有垫在图形下面的细节。
    const details = new Uint8Array(outside.length);
    for (const shape of list.slice(list.findLastIndex(({ part }) => part === "body") + 1)) {
      if (shape.part !== "detail") continue;
      for (const subpath of shape.subpaths) {
        const detail = rasterize([{ ...shape, subpaths: [subpath] }]);
        if (!overlaps(detail, glyph)) detail.forEach((value, index) => value && (details[index] = 1));
      }
    }
    const gap = gapBetween(glyph, details, MIN_GAP);
    if (gap < MIN_GAP - TOLERANCE) problems.push(`主体图形离细节 ${show(gap)},至少 ${MIN_GAP}`);

    // 实底的边缘折算成一圈描边,与线性风格用同一把尺子。
    const { left, right, top, bottom } = clearance(box, outside);
    const toEdge = { left: left - EDGE, right: right - EDGE, top: top - EDGE, bottom: bottom - EDGE };
    const toDetail = clearance(box, details);
    const nearest = {
      left: Math.min(toEdge.left, toDetail.left),
      right: Math.min(toEdge.right, toDetail.right),
      top: Math.min(toEdge.top, toDetail.top),
      bottom: Math.min(toEdge.bottom, toDetail.bottom),
    };
    edges = [nearest, toEdge];
  }

  // 单个图形看视觉中心;成组排布的图形(文字行、提示符)对齐包围盒即可。
  const eye = connected(glyph) ? eyeCenter(glyph, box) : boxCenter(box);
  const horizontal = edges.map((edge) => checkCentered("左右", edge.left, edge.right, box.left, box.right, eye[0]));
  const vertical = edges.map((edge) => checkCentered("上下", edge.top, edge.bottom, box.top, box.bottom, eye[1]));
  for (const results of [horizontal, vertical]) if (results.every((result) => result !== undefined)) problems.push(results[0] ?? "");
  return problems;
}

function checkCentered(axis: string, before: number, after: number, start: number, end: number, eye: number): string | undefined {
  // 外框在这个方向断开时没有可比的边界,由整体居中约束。
  if (!Number.isFinite(before) || !Number.isFinite(after)) return undefined;
  if (Math.abs(before - after) > MAX_IMBALANCE + TOLERANCE) return `主体图形${axis}净空 ${show(before)} / ${show(after)},相差超过 ${MAX_IMBALANCE}`;
  const offset = eye - (start - before + end + after) / 2;
  if (Math.abs(offset) > MAX_EYE_OFFSET + TOLERANCE) return `主体图形${axis}方向的视觉中心偏 ${show(offset)},应在 ±${MAX_EYE_OFFSET} 内`;
  return undefined;
}

/** 线性风格:互不相连的线之间,以及闭合图形内部,要留得下间隙。 */
function checkGaps(list: readonly Shape[]): string[] {
  const problems: string[] = [];
  const strokes = list.flatMap(({ subpaths, strokeWidth }) => subpaths.map((subpath) => ({ subpath, strokeWidth })));
  strokes.forEach(({ subpath, strokeWidth }, index) => {
    for (const other of strokes.slice(index + 1)) {
      const gap = distanceBetween(subpath, other.subpath) - (strokeWidth + other.strokeWidth) / 2;
      if (gap > 0.01 && gap < MIN_GAP - TOLERANCE) problems.push(`(${subpath.points[0]?.map(show)}) 与 (${other.subpath.points[0]?.map(show)}) 起始的两条线间隙 ${show(gap)},至少 ${MIN_GAP}`);
    }
    if (!subpath.closed) return;
    const hole = 2 * innerRadius(subpath) - strokeWidth;
    // 小到看不见的孔等于实心点,是允许的画法。
    if (hole > 0.3 && hole < MIN_GAP - TOLERANCE) problems.push(`(${subpath.points[0]?.map(show)}) 起始的闭合图形内孔 ${show(hole)},至少 ${MIN_GAP}`);
  });
  return problems;
}

/** 字母放不进外框时改为断开外框:主体图形比外框剩余部分更宽,且不与它相连。 */
function breaksOutline(list: readonly Shape[]): boolean {
  const glyph = rasterize(list.filter(({ part }) => part === "glyph"));
  const body = rasterize(list.filter(({ part }) => part === "body"));
  const [inner, outer] = [bounds(glyph), bounds(body)];
  return !!inner && !!outer && (inner.left < outer.left || inner.right > outer.right) && !overlaps(glyph, body);
}
