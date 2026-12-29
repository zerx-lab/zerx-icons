// solid 为了能动会拆成互相重叠的部件;文字色半透明时,重叠处会叠出深色。
// 这里算出它们的并集,供静止时使用。
import { FillRule, PathBoolean, PathBooleanOperation, pathFromPathData, type PathBooleanInput, pathToPathData } from "path-bool";
import { rasterize, shapes } from "./geometry.ts";
import type { SvgNode } from "./svg.ts";

/** 合并前后允许相差的采样点数,约 0.5 平方单位;圆弧展平的误差在此之内。 */
const TOLERANCE = 32;

/** 部件有重叠时返回合并成一条路径的图形,没有重叠返回 `undefined`。 */
export function mergeOverlaps(root: SvgNode): SvgNode | undefined {
  const list = shapes(root);
  if (list.some(({ strokeWidth }) => strokeWidth > 0)) throw new Error("solid 不能用描边,改成填充的轮廓");
  const masks = list.map((shape) => rasterize([shape]));
  const covered = rasterize(list);
  if (!covered.some((_, index) => masks.filter((mask) => mask[index]).length > 1)) return undefined;

  const union = new PathBoolean(paths(root, FillRule.NonZero)).get(PathBooleanOperation.Union).flat();
  const d = pathToPathData(union, 1e-4)
    .replace(/-?\d*\.?\d+(?:e-?\d+)?/g, (value) => String(Number(Number(value).toFixed(2))))
    .replace(/ ?([A-Z]) ?/g, "$1");
  const merged: SvgNode = { ...root, children: [{ tag: "path", attrs: { "data-part": "body", "fill-rule": "evenodd", d }, children: [] }] };
  const result = rasterize(shapes(merged));
  const different = covered.reduce((count, value, index) => count + (Boolean(value) === Boolean(result[index]) ? 0 : 1), 0);
  if (different > TOLERANCE) throw new Error(`重叠部件合并后与原图形相差 ${different} 个采样点`);
  return merged;
}

function paths(node: SvgNode, inherited: FillRule): PathBooleanInput[] {
  const rule = node.attrs["fill-rule"];
  const fillRule = rule === undefined ? inherited : rule === "evenodd" ? FillRule.EvenOdd : FillRule.NonZero;
  if (node.tag === "svg" || node.tag === "g") return node.children.flatMap((child) => paths(child, fillRule));
  if (node.tag !== "path") throw new Error(`solid 互相重叠的部件只能用 <path>,遇到 <${node.tag}>`);
  return [{ path: pathFromPathData(node.attrs.d ?? ""), fillRule }];
}
