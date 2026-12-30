/** DataTable 示例共用的图标:按 glyph 画一个 svg。 */
import type { Glyph } from "@zerx-ui/core/glyphs";
import { For } from "solid-js";

export function Icon(props: { glyph: Glyph }) {
  return (
    <svg
      width={16}
      height={16}
      viewBox={props.glyph.viewBox}
      fill="none"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <For each={props.glyph.paths}>{(d) => <path d={d} />}</For>
    </svg>
  );
}
