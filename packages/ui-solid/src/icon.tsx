import type { Glyph } from "@zerx-ui/core/glyphs";
import { For, splitProps, type JSX } from "solid-js";

export type IconProps = JSX.SvgSVGAttributes<SVGSVGElement> & {
  glyph: Glyph;
  /** 默认 1.5;样式里设了 `stroke-width` 的地方以样式为准。 */
  strokeWidth?: number;
};

export function Icon(props: IconProps): JSX.Element {
  const [local, rest] = splitProps(props, ["glyph", "strokeWidth"]);
  return (
    <svg
      // 尺寸一般由组件样式给,这里的 16 只是兜底。
      width={16}
      height={16}
      {...rest}
      viewBox={local.glyph.viewBox}
      fill="none"
      stroke="currentColor"
      stroke-width={local.strokeWidth ?? 1.5}
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <For each={local.glyph.paths}>{(d) => <path d={d} />}</For>
    </svg>
  );
}
