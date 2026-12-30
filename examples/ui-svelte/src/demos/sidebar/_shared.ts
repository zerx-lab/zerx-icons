/** 侧栏示例共用的图标与数据;组合部件在同目录的 `_*.svelte`。 */
import type { Glyph } from "@zerx-ui/core/glyphs";

const glyph = (...paths: string[]): Glyph => ({ viewBox: "0 0 24 24", paths });

export const glyphs = {
  home: glyph("M4 11l8-7 8 7", "M6 10v10h12V10"),
  inbox: glyph("M4 13l3-8h10l3 8v6H4z", "M4 13h5l1.5 2.5h3L15 13h5"),
  calendar: glyph("M5 6h14v14H5z", "M5 10h14", "M9 4v4", "M15 4v4"),
  chart: glyph("M6 20v-8", "M12 20V5", "M18 20v-6"),
  folder: glyph("M4 6h5l2 2h9v11H4z"),
  book: glyph("M5 5h5a2 2 0 0 1 2 2v12a2 2 0 0 0-2-2H5z", "M19 5h-5a2 2 0 0 0-2 2v12a2 2 0 0 1 2-2h5z"),
  users: glyph("M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7z", "M3 20c0-3.5 2.5-5.5 6-5.5s6 2 6 5.5", "M16 5a3 3 0 0 1 0 6", "M18 15c2 .8 3 2.5 3 5"),
  card: glyph("M4 6h16v12H4z", "M4 10h16"),
  star: glyph("M12 4l2.4 5 5.6.8-4 3.9 1 5.5-5-2.7-5 2.7 1-5.5-4-3.9 5.6-.8z"),
};

export interface Callout {
  id: string;
  title: string;
  body: string;
}
