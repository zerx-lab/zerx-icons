// 源 SVG 的受限子集:解析、校验、序列化。允许的写法见 AGENTS.md「图标源规范」。

export const STYLES = ["line", "solid", "duotone", "color"] as const;
export type Style = (typeof STYLES)[number];

export interface SvgNode {
  tag: string;
  attrs: Record<string, string>;
  children: SvgNode[];
}

const SHAPES = new Set(["path", "circle", "ellipse", "line", "polyline", "polygon", "rect", "g"]);
const PAINT_SERVERS = new Set(["linearGradient", "radialGradient", "stop", "clipPath"]);
const PARTS = new Set(["body", "detail", "glyph"]);
const ATTRS = new Set([
  "d", "cx", "cy", "r", "rx", "ry", "x", "y", "width", "height", "x1", "y1", "x2", "y2", "points",
  "fill", "fill-rule", "fill-opacity", "clip-rule", "opacity", "data-part", "data-move",
  "stroke", "stroke-width", "stroke-linecap", "stroke-linejoin", "stroke-opacity",
]);
const COLOR_ATTRS = new Set([
  "id", "clip-path", "gradientUnits", "gradientTransform", "fx", "fy", "offset", "stop-color", "stop-opacity",
]);

const TAG = /\s*<(\/?)([a-zA-Z]+)((?:\s+[a-zA-Z][a-zA-Z0-9:-]*="[^"<]*")*)\s*(\/?)>/y;
const ATTR = /([a-zA-Z][a-zA-Z0-9:-]*)="([^"]*)"/g;

export function parseSvg(text: string): SvgNode {
  const document: SvgNode = { tag: "", attrs: {}, children: [] };
  const open = [document];
  TAG.lastIndex = 0;
  let end = 0;
  for (let match = TAG.exec(text); match; match = TAG.exec(text)) {
    end = TAG.lastIndex;
    const [, closing, tag = "", rawAttrs = "", selfClosing] = match;
    if (closing) {
      if (open.pop()?.tag !== tag) throw new Error(`标签 </${tag}> 不匹配`);
      continue;
    }
    const node: SvgNode = { tag, attrs: {}, children: [] };
    for (const [, name = "", value = ""] of rawAttrs.matchAll(ATTR)) node.attrs[name] = value;
    open.at(-1)?.children.push(node);
    if (!selfClosing) open.push(node);
  }
  const rest = text.slice(end).trim();
  if (rest) throw new Error(`无法解析:${rest.slice(0, 60)}`);
  const [root, ...others] = document.children;
  if (open.length !== 1 || !root || others.length > 0 || root.tag !== "svg") throw new Error("必须只有一个闭合的 <svg> 根元素");
  return root;
}

/** 返回全部问题,空数组即通过。 */
export function validateSvg(root: SvgNode, style: Style): string[] {
  const problems: string[] = [];
  const { xmlns, viewBox, ...rootPaint } = root.attrs;
  if (xmlns !== "http://www.w3.org/2000/svg") problems.push("缺少 xmlns");
  if (viewBox !== "0 0 24 24") problems.push('viewBox 必须是 "0 0 24 24"');
  if (style === "line") {
    const expected = { fill: "none", stroke: "currentColor", "stroke-width": "2", "stroke-linecap": "round", "stroke-linejoin": "round" };
    for (const [name, value] of Object.entries(expected)) if (rootPaint[name] !== value) problems.push(`line 根元素必须有 ${name}="${value}"`);
  }

  const ids = new Set<string>();
  const references = new Set<string>();
  const visit = (node: SvgNode, attrs: Record<string, string>) => {
    for (const [name, value] of Object.entries(attrs)) {
      if (!ATTRS.has(name) && !(style === "color" && COLOR_ATTRS.has(name))) problems.push(`<${node.tag}> 不允许属性 ${name}`);
      if (name === "id") {
        if (ids.has(value)) problems.push(`重复的 id ${value}`);
        ids.add(value);
      }
      if (name === "data-part" && !PARTS.has(value)) problems.push(`未知部件 ${value}`);
      if (name === "data-move" && !/^[a-z]+(-[a-z0-9]+)*$/.test(value)) problems.push(`data-move="${value}" 必须是 kebab-case`);
      if (style === "line" && name === "stroke-width" && value !== "2") problems.push("line 的线宽必须是 2");
      if (name === "fill" || name === "stroke") {
        const monochrome = value === "currentColor" || value === "none";
        if (style === "color" ? value === "currentColor" : !monochrome) problems.push(`${style} 不允许 ${name}="${value}"`);
      }
      const reference = /^url\((.*)\)$/.exec(value)?.[1];
      if (reference?.startsWith("#")) references.add(reference.slice(1));
      else if (reference !== undefined) problems.push(`不允许外部引用 ${value}`);
    }
    for (const child of node.children) {
      if (!SHAPES.has(child.tag) && !(style === "color" && PAINT_SERVERS.has(child.tag))) problems.push(`${style} 不允许 <${child.tag}>`);
      visit(child, child.attrs);
    }
  };
  visit(root, rootPaint);
  for (const id of references) if (!ids.has(id)) problems.push(`引用了不存在的 id ${id}`);
  return problems;
}

/**
 * 紧凑输出。`idPrefix` 让多个图标内联进同一文档时 id 不冲突;
 * `parts` 保留 `data-part` 与 `data-move`,静态目标不需要它们。
 */
export function serializeSvg(node: SvgNode, idPrefix: string, parts = false): string {
  let attrs = "";
  for (const [name, value] of Object.entries(node.attrs)) {
    if ((name === "data-part" || name === "data-move") && !parts) continue;
    const scoped = name === "id" ? idPrefix + value : value.replace(/^url\(#/, `url(#${idPrefix}`);
    attrs += ` ${name}="${scoped}"`;
  }
  if (node.children.length === 0) return `<${node.tag}${attrs}/>`;
  return `<${node.tag}${attrs}>${node.children.map((child) => serializeSvg(child, idPrefix, parts)).join("")}</${node.tag}>`;
}
