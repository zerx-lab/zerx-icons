import type { Glyph } from "@zerx-ui/core/glyphs";

const glyph = (...paths: string[]): Glyph => ({ viewBox: "0 0 24 24", paths });

/** 四张功能卡,各示例共用。 */
export const features = [
  {
    title: "Spring motion",
    description: "Three speed tiers shared by every component",
    icon: glyph("M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0z"),
  },
  {
    title: "Keyboard ready",
    description: "Focus rings and ARIA roles built into each part",
    icon: glyph("M12 3l7 3v5c0 4.5-3 8.3-7 10-4-1.7-7-5.500-7-10V6z"),
  },
  {
    title: "Themeable",
    description: "Change radius, size and accent while it runs",
    icon: glyph(
      "M12 3a9 9 0 0 0 0 18c1.2 0 1.8-.8 1.8-1.7 0-1.2-1-1.6-1-2.6s.8-1.7 1.8-1.7H17a4 4 0 0 0 4-4c0-4.4-4-8-9-8z",
      "M7.5 11.5h.01",
      "M10 7.5h.01",
      "M14.5 7.5h.01",
    ),
  },
  {
    title: "Dark theme",
    description: "Colors follow light and dark without extra work",
    icon: glyph("M20 14.5A8.5 8.5 0 0 1 9.5 4a8.500 8.500 0 1 0 10.500 10.500z"),
  },
] as const;

export const brush = glyph("M14.5 4.5l5 5-7 7-5-5z", "M7.5 11.5L4 17a2 2 0 0 0 3 3l5.500-3.500");

export const grid = glyph("M4 4h7v7H4z", "M13 4h7v7h-7z", "M4 13h7v7H4z", "M13 13h7v7h-7z");
