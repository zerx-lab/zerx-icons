/**
 * 组件内部用的图标。画法统一:只描边(`fill="none"`、`stroke="currentColor"`)、
 * 线宽 1.5、圆头线帽与圆角连接、24 网格四周留 2 个单位。渲染成
 * `<svg viewBox={g.viewBox} fill="none" stroke="currentColor" stroke-width="1.5"
 * stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">`,每条路径一个 `<path>`。
 * 实心形状靠多圈描边叠满,使用处不需要区分填充。
 */
export interface Glyph {
  viewBox: "0 0 24 24";
  paths: readonly string[];
}

function glyph(...paths: string[]): Glyph {
  return { viewBox: "0 0 24 24", paths };
}

function circlePath(x: number, y: number, r: number): string {
  return `M${x + r} ${y}a${r} ${r} 0 1 1-${2 * r} 0 ${r} ${r} 0 0 1 ${2 * r} 0z`;
}

const FRAME = "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z";

export const check = /* @__PURE__ */ glyph("M5 12.5l4.5 4.5L19 7.5");
export const chevronDown = /* @__PURE__ */ glyph("M6 9l6 6 6-6");
export const chevronRight = /* @__PURE__ */ glyph("M9 6l6 6-6 6");
export const chevronLeft = /* @__PURE__ */ glyph("M15 6l-6 6 6 6");
export const chevronUp = /* @__PURE__ */ glyph("M6 15l6-6 6 6");
export const chevronsUpDown = /* @__PURE__ */ glyph("M8 9l4-4 4 4", "M8 15l4 4 4-4");
export const close = /* @__PURE__ */ glyph("M6 6l12 12", "M18 6L6 18");
export const plus = /* @__PURE__ */ glyph("M12 5v14", "M5 12h14");
export const minus = /* @__PURE__ */ glyph("M5 12h14");
export const search = /* @__PURE__ */ glyph(/* @__PURE__ */ circlePath(10.5, 10.5, 6.5), "M15.2 15.2L20 20");
export const copy = /* @__PURE__ */ glyph(
  "M11 9h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2z",
  "M5 15a1 1 0 0 1-1-1V6a2 2 0 0 1 2-2h8a1 1 0 0 1 1 1",
);
export const arrowUp = /* @__PURE__ */ glyph("M12 19V5", "M6 11l6-6 6 6");
export const arrowRight = /* @__PURE__ */ glyph("M5 12h14", "M13 6l6 6-6 6");
export const arrowLeft = /* @__PURE__ */ glyph("M19 12H5", "M11 6l-6 6 6 6");
export const arrowDown = /* @__PURE__ */ glyph("M12 5v14", "M6 13l6 6 6-6");
export const cornerDownLeft = /* @__PURE__ */ glyph("M9 10l-5 5 5 5", "M20 4v7a4 4 0 0 1-4 4H4");
export const stop = /* @__PURE__ */ glyph(
  "M8 7h8a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1z",
  "M8.25 8.25h7.5v7.5h-7.5z",
  "M9.5 9.5h5v5h-5z",
  "M10.75 10.75h2.5v2.5h-2.5z",
  "M12 12h.01",
);
export const spinner = /* @__PURE__ */ glyph("M20 12a8 8 0 1 1-8-8");
export const circle = /* @__PURE__ */ glyph(/* @__PURE__ */ circlePath(12, 12, 8));
export const dot = /* @__PURE__ */ glyph(
  /* @__PURE__ */ circlePath(12, 12, 3),
  /* @__PURE__ */ circlePath(12, 12, 1.75),
  /* @__PURE__ */ circlePath(12, 12, 0.5),
);
export const dots = /* @__PURE__ */ glyph(
  /* @__PURE__ */ circlePath(5, 12, 0.5),
  /* @__PURE__ */ circlePath(12, 12, 0.5),
  /* @__PURE__ */ circlePath(19, 12, 0.5),
);
export const clock = /* @__PURE__ */ glyph(/* @__PURE__ */ circlePath(12, 12, 9), "M12 7v5l3 2");
export const sliders = /* @__PURE__ */ glyph("M4 8h9", "M17 8h3", "M15 6v4", "M4 16h3", "M11 16h9", "M9 14v4");
export const calendar = /* @__PURE__ */ glyph(
  "M6 5h12a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z",
  "M4 10h16",
  "M8 3v4",
  "M16 3v4",
);
export const eyedropper = /* @__PURE__ */ glyph(
  "M10.5 6.5l7 7",
  "M2 22s4.5-.5 7-3L21 7a2.83 2.83 0 1 0-4-4L5 15c-2.5 2.5-3 7-3 7z",
);
export const paperclip = /* @__PURE__ */ glyph(
  "M19 11.5l-6.8 6.8a4.2 4.2 0 0 1-6-6L13 5.5a2.8 2.8 0 0 1 4 4l-6.8 6.8a1.4 1.4 0 0 1-2-2L14.5 8",
);
export const file = /* @__PURE__ */ glyph(
  "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5z",
  "M13.5 3v4.5H18",
);
export const image = /* @__PURE__ */ glyph(FRAME, /* @__PURE__ */ circlePath(9, 9, 1.5), "M20 15l-4.5-4.5L6 20");
export const sidebar = /* @__PURE__ */ glyph(FRAME, "M9.5 4v16");
export const externalLink = /* @__PURE__ */ glyph(
  "M14 4h6v6",
  "M20 4l-9 9",
  "M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4",
);
export const trash = /* @__PURE__ */ glyph(
  "M4 7h16",
  "M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2",
  "M6 7l.9 12.1a2 2 0 0 0 2 1.9h6.2a2 2 0 0 0 2-1.9L18 7",
  "M10 11v6",
  "M14 11v6",
);
export const pencil = /* @__PURE__ */ glyph("M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1z", "M13.5 6.5l3 3");
export const grip = /* @__PURE__ */ glyph(
  /* @__PURE__ */ circlePath(9, 6, 0.5),
  /* @__PURE__ */ circlePath(15, 6, 0.5),
  /* @__PURE__ */ circlePath(9, 12, 0.5),
  /* @__PURE__ */ circlePath(15, 12, 0.5),
  /* @__PURE__ */ circlePath(9, 18, 0.5),
  /* @__PURE__ */ circlePath(15, 18, 0.5),
);
export const pin = /* @__PURE__ */ glyph("M9 4h6", "M10 4v6l-3 3.5V15h10v-1.5L14 10V4", "M12 15v6");
export const eye = /* @__PURE__ */ glyph(
  "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6z",
  /* @__PURE__ */ circlePath(12, 12, 2.5),
);
export const eyeOff = /* @__PURE__ */ glyph(
  "M9.9 6.3A9.4 9.4 0 0 1 12 6c5.5 0 9 6 9 6a17 17 0 0 1-2.4 3.1",
  "M6.1 7.7C4.1 9.4 3 12 3 12s3.5 6 9 6a9 9 0 0 0 4-.9",
  "M10.2 10.2a2.5 2.5 0 0 0 3.6 3.6",
  "M4 4l16 16",
);
export const filter = /* @__PURE__ */ glyph("M4 5h16l-6 7v6l-4 2v-8z");
export const sort = /* @__PURE__ */ glyph("M8 5v14", "M4.5 15.5L8 19l3.5-3.5", "M16 19V5", "M12.5 8.5L16 5l3.5 3.5");
export const columns = /* @__PURE__ */ glyph(FRAME, "M9.33 4v16", "M14.67 4v16");
export const info = /* @__PURE__ */ glyph(/* @__PURE__ */ circlePath(12, 12, 9), "M12 11v5", "M12 8h.01");
export const alert = /* @__PURE__ */ glyph(
  "M10.3 4.9a2 2 0 0 1 3.4 0l7 12.1a2 2 0 0 1-1.7 3H5a2 2 0 0 1-1.7-3z",
  "M12 9.5v4",
  "M12 16.5h.01",
);
export const circleAlert = /* @__PURE__ */ glyph(/* @__PURE__ */ circlePath(12, 12, 9), "M12 8v4", "M12 16h.01");
export const success = /* @__PURE__ */ glyph(/* @__PURE__ */ circlePath(12, 12, 9), "M8 12.5l2.7 2.7L16 9.8");
export const undo = /* @__PURE__ */ glyph("M8 5L4 9l4 4", "M4 9h10.5a5.5 5.5 0 0 1 0 11H11");
