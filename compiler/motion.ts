// 动画描述:哪个部件做什么动作。动作表与依据见 docs/icon-design.md「动画」。
import { z } from "zod";
import { type Point, type Shape, shapes } from "./geometry.ts";
import { type Style, STYLES, type SvgNode } from "./svg.ts";

const Pair = z.tuple([z.number(), z.number()]);
const parts = <T extends z.ZodType>(part: T) =>
  z.record(z.string(), part).refine((value) => Object.keys(value).length > 0, "至少要有一个部件");
const within = (limit: number) => Pair.refine(([x, y]) => Math.hypot(x, y) <= limit, `平移不能超过 ${limit}`);
/** 保持静止的风格:镂空的图形无法单独移动时才写。 */
const still = z.array(z.enum(STYLES)).min(1).optional();

export const Motion = z.discriminatedUnion("action", [
  z.strictObject({
    action: z.literal("hold"),
    still,
    parts: parts(
      z.strictObject({
        translate: within(4).optional(),
        rotate: z.number().min(-20).max(20).optional(),
        scale: z.number().min(0.85).max(1.15).optional(),
        origin: Pair.optional(),
      }),
    ),
  }),
  z.strictObject({ action: z.literal("nudge"), still, parts: parts(z.strictObject({ translate: within(2) })) }),
  z.strictObject({ action: z.literal("spin"), still, parts: parts(z.strictObject({ rotate: z.number().min(-360).max(360), origin: Pair })) }),
  z.strictObject({ action: z.literal("swing"), still, parts: parts(z.strictObject({ rotate: z.number().min(-12).max(12), origin: Pair })) }),
  // together:这个部件的描边同时开始,用于成对、对称的线;不写则逐条依次开始。
  z.strictObject({ action: z.literal("draw"), still, parts: parts(z.strictObject({ together: z.literal(true).optional() })) }),
  z.strictObject({ action: z.literal("pop"), still, parts: parts(z.strictObject({ scale: z.number().min(0.9).max(1.1), origin: Pair })) }),
  z.strictObject({ action: z.literal("blink"), still, parts: parts(z.strictObject({ opacity: z.number().min(0.4).max(1) })) }),
]);
export type Motion = z.infer<typeof Motion>;

/** 一个部件在某一刻的姿态,各后端按 平移 → 绕原点旋转、缩放 的顺序合成。 */
export interface Pose {
  translate: Point;
  rotate: number;
  scale: number;
  origin: Point;
}

/** 任一动作的部件写法。 */
export type PartMotion = Partial<Pose> & { opacity?: number; together?: true };

const REST: Pose = { translate: [0, 0], rotate: 0, scale: 1, origin: [12, 12] };

/** `draw` 的描边第几个开始,0 起。按文档顺序对每条描边调用一次返回的函数。 */
export function strokeOrder(motion: Motion): (part: string) => number {
  let order = -1;
  let previous: string | undefined;
  return (part) => {
    const together = motion.action === "draw" && motion.parts[part]?.together;
    if (!together || part !== previous) order++;
    previous = part;
    return order;
  };
}

/** 动作经过的极限姿态,每项是部件名到姿态的表。 */
export function extremes(motion: Motion): Record<string, Pose>[] {
  const each = (pose: (part: Partial<Pose>) => Partial<Pose>) =>
    Object.fromEntries(Object.entries<PartMotion>(motion.parts).map(([name, part]): [string, Pose] => [name, { ...REST, ...pose(part) }]));
  switch (motion.action) {
    case "hold":
    case "nudge":
    case "pop":
      return [each((part) => part)];
    case "swing":
      return [1, -1].map((side) => each((part) => ({ ...part, rotate: (part.rotate ?? 0) * side })));
    case "spin":
      return Array.from({ length: 8 }, (_, step) => each((part) => ({ ...part, rotate: ((part.rotate ?? 0) * (step + 1)) / 8 })));
    case "draw":
    case "blink":
      return [];
  }
}

export function place([x, y]: Point, { translate, rotate, scale, origin }: Pose): Point {
  const angle = (rotate * Math.PI) / 180;
  const [dx, dy] = [(x - origin[0]) * scale, (y - origin[1]) * scale];
  return [origin[0] + translate[0] + dx * Math.cos(angle) - dy * Math.sin(angle), origin[1] + translate[1] + dx * Math.sin(angle) + dy * Math.cos(angle)];
}

/** 返回全部问题,空数组即通过。 */
export function checkMotion(svg: Partial<Record<Style, SvgNode>>, motion: Motion | undefined): string[] {
  const problems: string[] = [];
  const expected = Object.keys(motion?.parts ?? {}).sort();
  for (const style of STYLES) {
    const root = svg[style];
    if (!root) continue;
    if (nested(root, false)) problems.push(`${style}: data-move 不能嵌套`);
    const list = shapes(root);
    const marked = [...new Set(list.map(({ move }) => move).filter(Boolean))].sort();
    if (motion?.still?.includes(style)) {
      if (marked.length > 0) problems.push(`${style}: 已声明保持静止,不应再有 data-move`);
      continue;
    }
    if (marked.join() !== expected.join()) {
      problems.push(`${style}: data-move 是 [${marked}],motion.json 里是 [${expected}]`);
      continue;
    }
    if (!motion) continue;
    if (motion.action === "draw" && list.some(({ move, filled, strokeWidth }) => move && (filled || strokeWidth === 0)))
      problems.push(`${style}: draw 只能用于没有填充的描边`);
    for (const pose of extremes(motion)) {
      const outside = list.find((shape) => leavesCanvas(shape, pose[shape.move]));
      if (!outside) continue;
      problems.push(`${style}: 部件 ${outside.move} 运动时越出画布`);
      break;
    }
  }
  return problems;
}

const nested = (node: SvgNode, inside: boolean): boolean => {
  const moves = node.attrs["data-move"] !== undefined;
  return (moves && inside) || node.children.some((child) => nested(child, inside || moves));
};

function leavesCanvas({ subpaths, strokeWidth }: Shape, pose: Pose | undefined): boolean {
  if (!pose) return false;
  const reach = (strokeWidth * pose.scale) / 2;
  return subpaths.some(({ points }) =>
    points.some((point) => {
      const [x, y] = place(point, pose);
      return Math.min(x, y) - reach < -0.01 || Math.max(x, y) + reach > 24.01;
    }),
  );
}
