// solid 为了能动会拆成互相重叠的部件;文字色半透明时,重叠处会叠出深色。
// 这里算出它们的并集,供静止时使用。`draw` 的部件是描边,一并转成填充的轮廓。
import { FillRule, PathBoolean, PathBooleanOperation, pathFromPathData, type PathBooleanInput, pathToPathData } from "path-bool";
import { pathSubpaths, type Point, rasterize, shapes } from "./geometry.ts";
import type { SvgNode } from "./svg.ts";

/** 合并前后允许相差的采样点数,约 0.5 平方单位;圆弧展平的误差在此之内。 */
const TOLERANCE = 32;

/** 部件有重叠或描边时返回合并成一条路径的图形,否则返回 `undefined`。 */
export function mergeOverlaps(root: SvgNode): SvgNode | undefined {
  const list = shapes(root);
  const strokes = list.filter(({ strokeWidth }) => strokeWidth > 0);
  if (strokes.some(({ move }) => !move)) throw new Error("solid 里不动的图形不能用描边,改成填充的轮廓");
  const masks = list.map((shape) => rasterize([shape]));
  const covered = rasterize(list);
  if (strokes.length === 0 && !covered.some((_, index) => masks.filter((mask) => mask[index]).length > 1)) return undefined;

  const union = new PathBoolean(paths(root, {})).get(PathBooleanOperation.Union).flat();
  const d = pathToPathData(union, 1e-4)
    .replace(/-?\d*\.?\d+(?:e-?\d+)?/g, (value) => String(Number(Number(value).toFixed(2))))
    .replace(/ ?([A-Z]) ?/g, "$1");
  const merged: SvgNode = { ...root, children: [{ tag: "path", attrs: { "data-part": "body", "fill-rule": "evenodd", d }, children: [] }] };
  const result = rasterize(shapes(merged));
  const different = covered.reduce((count, value, index) => count + (Boolean(value) === Boolean(result[index]) ? 0 : 1), 0);
  if (different > TOLERANCE) throw new Error(`重叠部件合并后与原图形相差 ${different} 个采样点`);
  return merged;
}

function paths(node: SvgNode, inherited: Record<string, string>): PathBooleanInput[] {
  const attrs = { ...inherited, ...node.attrs };
  if (node.tag === "svg" || node.tag === "g") return node.children.flatMap((child) => paths(child, attrs));
  if (node.tag !== "path") throw new Error(`solid 互相重叠的部件只能用 <path>,遇到 <${node.tag}>`);
  const d = attrs.d ?? "";
  if ((attrs.stroke ?? "none") === "none") return [{ path: pathFromPathData(d), fillRule: attrs["fill-rule"] === "evenodd" ? FillRule.EvenOdd : FillRule.NonZero }];
  if (attrs["stroke-linecap"] !== "round" || attrs["stroke-linejoin"] !== "round") throw new Error("solid 的描边必须是圆角端点与连接");
  return [{ path: pathFromPathData(strokeOutline(d, Number(attrs["stroke-width"] ?? 1) / 2)), fillRule: FillRule.NonZero }];
}

/** 圆角描边的轮廓:中心线向两侧平移,两端补半圆。自交处由非零规则与求并消掉。 */
function strokeOutline(d: string, radius: number): string {
  const cap = `A${radius} ${radius} 0 0 1 `;
  return pathSubpaths(d)
    .flatMap(({ points, closed }) => smoothRuns(closed ? [...points, ...points.slice(0, 1)] : points))
    .map((points) => {
      const normals = points.map((point, index): Point => {
        const before = direction(points[index - 1] ?? point, point) ?? direction(point, points[index + 1] ?? point) ?? [1, 0];
        const after = direction(point, points[index + 1] ?? point) ?? before;
        const [x, y] = [before[0] + after[0], before[1] + after[1]];
        // 斜接:平移后的两条边仍离中心线 radius。
        const scale = (2 * radius) / (x * x + y * y);
        return [y * scale, -x * scale];
      });
      const side = (sign: number) => points.map(([x, y], index) => `${(x + sign * (normals[index]?.[0] ?? 0)).toFixed(4)} ${(y + sign * (normals[index]?.[1] ?? 0)).toFixed(4)}`);
      const [left, right] = [side(1), side(-1).reverse()];
      return `M${left.join("L")}${cap}${right.join("L")}${cap}${left[0]}Z`;
    })
    .join("");
}

/** 在转角处断开折线:各段自带半圆端点,拼起来就是圆角连接。 */
function smoothRuns(points: readonly Point[]): Point[][] {
  const runs: Point[][] = [];
  let run: Point[] = [];
  for (const point of points) {
    const last = run.at(-1);
    const next = last && direction(last, point);
    if (last && !next) continue;
    const previous = run.at(-2);
    const current = last && previous && direction(previous, last);
    if (last && next && current && current[0] * next[0] + current[1] * next[1] < 0.9) {
      runs.push(run);
      run = [last];
    }
    run.push(point);
  }
  return [...runs, run];
}

function direction([ax, ay]: Point, [bx, by]: Point): Point | undefined {
  const length = Math.hypot(bx - ax, by - ay);
  return length < 1e-6 ? undefined : [(bx - ax) / length, (by - ay) / length];
}
