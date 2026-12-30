// 几何测量:把源 SVG 展平为折线并栅格化,供 design.ts 量边距、面积与重心。
import type { SvgNode } from "./svg.ts";

/** 每个 SVG 单位的采样数;边界误差不超过 1/16。 */
const SCALE = 8;
const SIZE = 24 * SCALE;

export type Point = readonly [x: number, y: number];
export type Mask = Uint8Array;

export interface Subpath {
  points: Point[];
  closed: boolean;
}

/** 一个图形元素,属性已含从父级继承的部分。 */
export interface Shape {
  part: string;
  /** 所属的可动部件,空串表示不动。 */
  move: string;
  subpaths: Subpath[];
  filled: boolean;
  evenOdd: boolean;
  /** 0 表示没有描边。 */
  strokeWidth: number;
  roundCap: boolean;
  clip: Shape[] | undefined;
}

export interface Box {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

const INHERITED = ["fill", "fill-rule", "stroke", "stroke-width", "stroke-linecap", "data-part", "data-move", "clip-path"];

export function shapes(root: SvgNode): Shape[] {
  const clips = new Map<string, SvgNode>();
  const index = (node: SvgNode) => {
    if (node.tag === "clipPath" && node.attrs.id) clips.set(node.attrs.id, node);
    node.children.forEach(index);
  };
  index(root);

  const collect = (node: SvgNode, inherited: Record<string, string>): Shape[] => {
    const attrs = { ...inherited, ...node.attrs };
    if (node.tag === "svg" || node.tag === "g") {
      const passed = Object.fromEntries(INHERITED.flatMap((name) => (attrs[name] === undefined ? [] : [[name, attrs[name]]])));
      return node.children.flatMap((child) => collect(child, passed));
    }
    const subpaths = outline(node.tag, node.attrs);
    if (subpaths.length === 0) return [];
    const clip = clips.get(/^url\(#(.*)\)$/.exec(attrs["clip-path"] ?? "")?.[1] ?? "");
    return [
      {
        part: attrs["data-part"] ?? "",
        move: attrs["data-move"] ?? "",
        subpaths,
        filled: attrs.fill !== "none",
        evenOdd: attrs["fill-rule"] === "evenodd",
        strokeWidth: (attrs.stroke ?? "none") === "none" ? 0 : Number(attrs["stroke-width"] ?? 1),
        roundCap: attrs["stroke-linecap"] === "round",
        clip: clip?.children.flatMap((child) => collect(child, {})),
      },
    ];
  };
  return collect(root, {});
}

function outline(tag: string, attrs: Record<string, string>): Subpath[] {
  const n = (name: string) => Number(attrs[name] ?? 0);
  const ellipse = (cx: number, cy: number, rx: number, ry: number) => pathSubpaths(`M${cx - rx} ${cy}a${rx} ${ry} 0 1 0 ${2 * rx} 0a${rx} ${ry} 0 1 0 ${-2 * rx} 0z`);
  switch (tag) {
    case "path":
      return pathSubpaths(attrs.d ?? "");
    case "circle":
      return ellipse(n("cx"), n("cy"), n("r"), n("r"));
    case "ellipse":
      return ellipse(n("cx"), n("cy"), n("rx"), n("ry"));
    case "line":
      return pathSubpaths(`M${n("x1")} ${n("y1")}L${n("x2")} ${n("y2")}`);
    case "polyline":
      return pathSubpaths(`M${attrs.points}`);
    case "polygon":
      return pathSubpaths(`M${attrs.points}z`);
    case "rect": {
      const [x, y, w, h] = [n("x"), n("y"), n("width"), n("height")];
      const rx = Math.min(Number(attrs.rx ?? attrs.ry ?? 0), w / 2);
      const ry = Math.min(Number(attrs.ry ?? attrs.rx ?? 0), h / 2);
      const corner = (dx: number, dy: number) => `a${rx} ${ry} 0 0 1 ${dx} ${dy}`;
      return pathSubpaths(
        `M${x + rx} ${y}h${w - 2 * rx}${corner(rx, ry)}v${h - 2 * ry}${corner(-rx, ry)}h${2 * rx - w}${corner(-rx, -ry)}v${2 * ry - h}${corner(rx, -ry)}z`,
      );
    }
    default:
      return [];
  }
}

const NUMBER = "([-+]?(?:\\d+\\.?\\d*|\\.\\d+)(?:e[-+]?\\d+)?)";
const NUMBERS = new RegExp(NUMBER, "g");
/** 圆弧的两个标志位可以与后面的数字连写,须单独切分。 */
const ARC = new RegExp([NUMBER, NUMBER, NUMBER, "([01])", "([01])", NUMBER, NUMBER].join("[\\s,]*"), "g");
const ARITY: Record<string, number> = { M: 2, L: 2, H: 1, V: 1, C: 6, S: 4, Q: 4, T: 2, A: 7, Z: 0 };

export function pathSubpaths(d: string): Subpath[] {
  const result: Subpath[] = [];
  let current: Subpath | undefined;
  let [x, y, startX, startY, controlX, controlY] = [0, 0, 0, 0, 0, 0];
  let previous = "";
  const lineTo = (toX: number, toY: number) => {
    if (!current) result.push((current = { points: [[x, y]], closed: false }));
    current.points.push([toX, toY]);
    [x, y] = [toX, toY];
  };
  const curve = (at: (t: number) => Point, steps: number) => {
    for (let step = 1; step <= steps; step++) lineTo(...at(step / steps));
  };

  for (const [, letter = "", body = ""] of d.matchAll(/([a-zA-Z])([^a-zA-Z]*)/g)) {
    const upper = letter.toUpperCase();
    const arity = ARITY[upper];
    if (arity === undefined) throw new Error(`未知的路径命令 ${letter}`);
    if (upper === "Z") {
      if (current) current.closed = true;
      current = undefined;
      [x, y, previous] = [startX, startY, "Z"];
      continue;
    }
    const numbers = [...body.matchAll(upper === "A" ? ARC : NUMBERS)].flatMap((match) => match.slice(1).map(Number));
    if (numbers.length === 0 || numbers.length % arity !== 0) throw new Error(`路径命令 ${letter} 的参数个数不对`);
    for (let offset = 0; offset < numbers.length; offset += arity) {
      const relative = letter !== upper;
      const [baseX, baseY] = relative ? [x, y] : [0, 0];
      const [fromX, fromY] = [x, y];
      const v = (position: number) => numbers[offset + position] ?? 0;
      const px = (position: number) => baseX + v(position);
      const py = (position: number) => baseY + v(position);
      if (upper === "M" && offset === 0) {
        [x, y] = [px(0), py(1)];
        [startX, startY] = [x, y];
        current = undefined;
      } else if (upper === "M" || upper === "L") lineTo(px(0), py(1));
      else if (upper === "H") lineTo(px(0), y);
      else if (upper === "V") lineTo(x, py(0));
      else if (upper === "C" || upper === "S") {
        const smooth = upper === "S";
        const [x1, y1] = smooth ? (/[CS]/.test(previous) ? [2 * x - controlX, 2 * y - controlY] : [x, y]) : [px(0), py(1)];
        const shift = smooth ? 0 : 2;
        const [x2, y2, toX, toY] = [px(shift), py(shift + 1), px(shift + 2), py(shift + 3)];
        curve((t) => [cubic(t, fromX, x1, x2, toX), cubic(t, fromY, y1, y2, toY)], 16);
        [controlX, controlY] = [x2, y2];
      } else if (upper === "Q" || upper === "T") {
        const smooth = upper === "T";
        const [x1, y1] = smooth ? (/[QT]/.test(previous) ? [2 * x - controlX, 2 * y - controlY] : [x, y]) : [px(0), py(1)];
        const [toX, toY] = smooth ? [px(0), py(1)] : [px(2), py(3)];
        curve((t) => [quadratic(t, fromX, x1, toX), quadratic(t, fromY, y1, toY)], 8);
        [controlX, controlY] = [x1, y1];
      } else {
        const at = arc(fromX, fromY, v(0), v(1), v(2), v(3) === 1, v(4) === 1, px(5), py(6));
        if (at) curve(at, 24);
        else lineTo(px(5), py(6));
      }
      previous = upper;
    }
  }
  // 只有一个 M 的子路径不画任何东西;零长线段(圆点)仍保留。
  return result;
}

/** 坐标与半径乘以 `factor`,圆弧的角度与标志位不变。 */
export function scalePath(d: string, factor: number): string {
  const scale = (value: number) => Math.round(value * factor * 1000) / 1000;
  return [...d.matchAll(/([a-zA-Z])([^a-zA-Z]*)/g)]
    .map(([, letter = "", body = ""]) => {
      if (ARITY[letter.toUpperCase()] === undefined) throw new Error(`未知的路径命令 ${letter}`);
      if (letter.toUpperCase() !== "A") return letter + [...body.matchAll(NUMBERS)].map(([number]) => scale(Number(number))).join(" ");
      return letter + [...body.matchAll(ARC)].map((match) => match.slice(1).map((value, index) => (index >= 2 && index <= 4 ? Number(value) : scale(Number(value)))).join(" ")).join(" ");
    })
    .join("");
}

const cubic = (t: number, a: number, b: number, c: number, d: number) => (1 - t) ** 3 * a + 3 * (1 - t) ** 2 * t * b + 3 * (1 - t) * t ** 2 * c + t ** 3 * d;
const quadratic = (t: number, a: number, b: number, c: number) => (1 - t) ** 2 * a + 2 * (1 - t) * t * b + t ** 2 * c;

/** 端点参数转圆心参数,见 SVG 规范附录 B.2.4;半径为 0 时返回 undefined。 */
function arc(x0: number, y0: number, rx: number, ry: number, degrees: number, large: boolean, sweep: boolean, x1: number, y1: number): ((t: number) => Point) | undefined {
  if (rx === 0 || ry === 0 || (x0 === x1 && y0 === y1)) return undefined;
  const [cos, sin] = [Math.cos((degrees * Math.PI) / 180), Math.sin((degrees * Math.PI) / 180)];
  const [halfX, halfY] = [(x0 - x1) / 2, (y0 - y1) / 2];
  const [ux, uy] = [cos * halfX + sin * halfY, cos * halfY - sin * halfX];
  const grow = Math.max(1, Math.sqrt((ux / rx) ** 2 + (uy / ry) ** 2));
  const [a, b] = [Math.abs(rx) * grow, Math.abs(ry) * grow];
  const denominator = (a * uy) ** 2 + (b * ux) ** 2;
  const factor = (large === sweep ? -1 : 1) * Math.sqrt(Math.max(0, ((a * b) ** 2 - denominator) / denominator));
  const [centerU, centerV] = [(factor * a * uy) / b, (-factor * b * ux) / a];
  const [centerX, centerY] = [cos * centerU - sin * centerV + (x0 + x1) / 2, sin * centerU + cos * centerV + (y0 + y1) / 2];
  const start = Math.atan2((uy - centerV) / b, (ux - centerU) / a);
  let delta = Math.atan2((-uy - centerV) / b, (-ux - centerU) / a) - start;
  if (sweep && delta < 0) delta += 2 * Math.PI;
  if (!sweep && delta > 0) delta -= 2 * Math.PI;
  return (t) => {
    const [u, v] = [a * Math.cos(start + delta * t), b * Math.sin(start + delta * t)];
    return [centerX + cos * u - sin * v, centerY + sin * u + cos * v];
  };
}

function segmentDistance([px, py]: Point, [ax, ay]: Point, [bx, by]: Point): number {
  const [dx, dy] = [bx - ax, by - ay];
  const length = dx * dx + dy * dy;
  const t = length === 0 ? 0 : Math.max(0, Math.min(1, ((px - ax) * dx + (py - ay) * dy) / length));
  return Math.hypot(px - ax - t * dx, py - ay - t * dy);
}

function segments({ points, closed }: Subpath): [Point, Point][] {
  const [first] = points;
  const list = points.slice(1).map((point, index): [Point, Point] => [points[index] ?? point, point]);
  const last = points.at(-1);
  if (closed && first && last) list.push([last, first]);
  return list;
}

/** 中心线总长。略微放大:展平成折线会少算,少算会让画完的描边缺一截。 */
export function strokeLength(d: string): number {
  let length = 0;
  for (const { points, closed } of pathSubpaths(d)) {
    let previous = closed ? points.at(-1) : undefined;
    for (const point of points) {
      if (previous) length += Math.hypot(point[0] - previous[0], point[1] - previous[1]);
      previous = point;
    }
  }
  return Math.ceil(length * 100) / 100 + 0.1;
}

export function distanceTo(point: Point, subpath: Subpath): number {
  return Math.min(...segments(subpath).map(([a, b]) => segmentDistance(point, a, b)));
}

/** 两条中心线的最近距离;相交时为 0。 */
export function distanceBetween(a: Subpath, b: Subpath): number {
  const crosses = segments(a).some(([p, q]) => segments(b).some(([r, s]) => side(p, q, r) !== side(p, q, s) && side(r, s, p) !== side(r, s, q)));
  if (crosses) return 0;
  return Math.min(...a.points.map((point) => distanceTo(point, b)), ...b.points.map((point) => distanceTo(point, a)));
}

const side = ([ax, ay]: Point, [bx, by]: Point, [px, py]: Point) => (bx - ax) * (py - ay) - (by - ay) * (px - ax) > 0;

const cell = (index: number) => (index + 0.5) / SCALE;
const cellFrom = (value: number) => Math.max(0, Math.floor(value * SCALE));
const cellTo = (value: number) => Math.min(SIZE - 1, Math.ceil(value * SCALE));

/** 图形的墨迹:不分颜色与不透明度,画到的格子为 1。 */
export function rasterize(list: readonly Shape[]): Mask {
  const mask = new Uint8Array(SIZE * SIZE);
  for (const shape of list) {
    const own = shape.clip ? new Uint8Array(SIZE * SIZE) : mask;
    if (shape.filled) fill(own, shape);
    if (shape.strokeWidth > 0) stroke(own, shape);
    if (!shape.clip) continue;
    const allowed = rasterize(shape.clip);
    for (let index = 0; index < own.length; index++) if (own[index] && allowed[index]) mask[index] = 1;
  }
  return mask;
}

function fill(mask: Mask, { subpaths, evenOdd }: Pick<Shape, "subpaths" | "evenOdd">) {
  const edges = subpaths.flatMap((subpath) => segments({ ...subpath, closed: true }));
  for (let row = 0; row < SIZE; row++) {
    const y = cell(row);
    const crossings: [x: number, direction: number][] = [];
    for (const [[ax, ay], [bx, by]] of edges) if (ay <= y !== by <= y) crossings.push([ax + ((y - ay) * (bx - ax)) / (by - ay), by > ay ? 1 : -1]);
    crossings.sort(([a], [b]) => a - b);
    let winding = 0;
    crossings.forEach(([x, direction], index) => {
      winding += evenOdd ? 1 : direction;
      const next = crossings[index + 1];
      if (!next || (evenOdd ? winding % 2 === 0 : winding === 0)) return;
      const from = Math.max(0, Math.ceil(x * SCALE - 0.5));
      const to = Math.min(SIZE, Math.ceil(next[0] * SCALE - 0.5));
      if (to > from) mask.fill(1, row * SIZE + from, row * SIZE + to);
    });
  }
}

function stroke(mask: Mask, { subpaths, strokeWidth, roundCap }: Shape) {
  const radius = strokeWidth / 2;
  for (const subpath of subpaths) {
    const list = segments(subpath);
    const flat = !roundCap && !subpath.closed;
    // 每个采样点都要算一次距离,这里展开 segmentDistance 以避免分配。
    list.forEach(([[ax, ay], [bx, by]], index) => {
      const [dx, dy] = [bx - ax, by - ay];
      const length = dx * dx + dy * dy;
      const minimum = flat && index === 0 ? 0 : -Infinity;
      const maximum = flat && index === list.length - 1 ? 1 : Infinity;
      const [fromColumn, toColumn] = [cellFrom(Math.min(ax, bx) - radius), cellTo(Math.max(ax, bx) + radius)];
      const toRow = cellTo(Math.max(ay, by) + radius);
      for (let row = cellFrom(Math.min(ay, by) - radius); row <= toRow; row++) {
        const y = cell(row) - ay;
        for (let column = fromColumn; column <= toColumn; column++) {
          const x = cell(column) - ax;
          const t = length === 0 ? 0 : (x * dx + y * dy) / length;
          if (t < minimum || t > maximum) continue;
          const clamped = t < 0 ? 0 : t > 1 ? 1 : t;
          if ((x - clamped * dx) ** 2 + (y - clamped * dy) ** 2 <= radius * radius) mask[row * SIZE + column] = 1;
        }
      }
    });
  }
}

export function bounds(mask: Mask): Box | undefined {
  let [left, top, right, bottom] = [SIZE, SIZE, -1, -1];
  for (let row = 0; row < SIZE; row++)
    for (let column = 0; column < SIZE; column++) {
      if (!mask[row * SIZE + column]) continue;
      left = Math.min(left, column);
      right = Math.max(right, column);
      top = Math.min(top, row);
      bottom = row;
    }
  if (right < 0) return undefined;
  return { left: left / SCALE, top: top / SCALE, right: (right + 1) / SCALE, bottom: (bottom + 1) / SCALE };
}

/** 填满内部孔洞后的外轮廓。 */
export function silhouette(mask: Mask): Mask {
  const outside = new Uint8Array(mask.length);
  const queue: number[] = [];
  const visit = (index: number) => {
    if (mask[index] || outside[index]) return;
    outside[index] = 1;
    queue.push(index);
  };
  for (let edge = 0; edge < SIZE; edge++) for (const index of [edge, (SIZE - 1) * SIZE + edge, edge * SIZE, edge * SIZE + SIZE - 1]) visit(index);
  for (let index = queue.pop(); index !== undefined; index = queue.pop()) {
    const column = index % SIZE;
    if (column > 0) visit(index - 1);
    if (column < SIZE - 1) visit(index + 1);
    if (index >= SIZE) visit(index - SIZE);
    if (index < SIZE * (SIZE - 1)) visit(index + SIZE);
  }
  return outside.map((value) => 1 - value);
}

/** 墨迹是否连成一片。 */
export function connected(mask: Mask): boolean {
  const rest = Uint8Array.from(mask);
  const queue = [rest.indexOf(1)];
  for (let index = queue.pop(); index !== undefined; index = queue.pop()) {
    if (!rest[index]) continue;
    rest[index] = 0;
    // 图标离画布边缘至少 2,左右相邻的下标不会跨行。
    queue.push(index - 1, index + 1, index - SIZE, index + SIZE);
  }
  return !rest.includes(1);
}

export function area(mask: Mask): number {
  return mask.reduce((sum, value) => sum + value, 0) / SCALE ** 2;
}

export function centroid(mask: Mask): Point {
  let [sumX, sumY, count] = [0, 0, 0];
  mask.forEach((value, index) => {
    if (!value) return;
    sumX += index % SIZE;
    sumY += Math.floor(index / SIZE);
    count++;
  });
  return [cell(sumX / count), cell(sumY / count)];
}

export const overlaps = (a: Mask, b: Mask) => a.some((value, index) => value === 1 && b[index] === 1);

/** 两块墨迹之间的最近距离,超过 `limit` 时返回 Infinity。 */
export function gapBetween(a: Mask, b: Mask, limit: number): number {
  const reach = Math.ceil(limit * SCALE) + 1;
  let nearest = Infinity;
  a.forEach((value, index) => {
    if (!value || (a[index - 1] && a[index + 1] && a[index - SIZE] && a[index + SIZE])) return;
    const [row, column] = [Math.floor(index / SIZE), index % SIZE];
    for (let y = Math.max(0, row - reach); y <= Math.min(SIZE - 1, row + reach); y++)
      for (let x = Math.max(0, column - reach); x <= Math.min(SIZE - 1, column + reach); x++)
        if (b[y * SIZE + x]) nearest = Math.min(nearest, Math.hypot(x - column, y - row) - 1);
  });
  return nearest / SCALE <= limit ? nearest / SCALE : Infinity;
}

/** 从 `box` 的四边向外,到第一个 `obstacle` 格子的距离;一直到画布边都没有则为 Infinity。 */
export function clearance(box: Box, obstacle: Mask): Box {
  const [left, top, right, bottom] = [box.left, box.top, box.right, box.bottom].map((value) => Math.round(value * SCALE)) as [number, number, number, number];
  const scan = (start: number, step: number, from: number, to: number, at: (along: number, across: number) => number) => {
    for (let along = start, distance = 0; along >= 0 && along < SIZE; along += step, distance++)
      for (let across = from; across < to; across++) if (obstacle[at(along, across)]) return distance / SCALE;
    return Infinity;
  };
  const horizontal = (along: number, across: number) => across * SIZE + along;
  const vertical = (along: number, across: number) => along * SIZE + across;
  return {
    left: scan(left - 1, -1, top, bottom, horizontal),
    right: scan(right, 1, top, bottom, horizontal),
    top: scan(top - 1, -1, left, right, vertical),
    bottom: scan(bottom, 1, left, right, vertical),
  };
}

/** 闭合图形内能放下的最大圆的半径,未扣除线宽。 */
export function innerRadius(subpath: Subpath): number {
  const inside = new Uint8Array(SIZE * SIZE);
  fill(inside, { subpaths: [subpath], evenOdd: false });
  let radius = 0;
  for (let row = 0; row < SIZE; row += 2)
    for (let column = 0; column < SIZE; column += 2)
      if (inside[row * SIZE + column]) radius = Math.max(radius, distanceTo([cell(column), cell(row)], subpath));
  return radius;
}
