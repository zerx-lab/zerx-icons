/** 原语内部共用的 DOM 读取。 */

/** 以 `root` 的 padding box 左上角为原点的布局坐标,不受 transform 影响。 */
export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export function offsetRect(element: HTMLElement, root: HTMLElement): Rect | null {
  // 在还没排版的弹层里所有 offset 都是 0,不能当成测量结果。
  if (element.offsetParent === null && element.offsetWidth === 0 && element.offsetHeight === 0) return null;
  let x = element.offsetLeft;
  let y = element.offsetTop;
  let parent = element.offsetParent as HTMLElement | null;
  while (parent && parent !== root && root.contains(parent)) {
    x += parent.offsetLeft + parent.clientLeft;
    y += parent.offsetTop + parent.clientTop;
    parent = parent.offsetParent as HTMLElement | null;
  }
  if (parent !== root) {
    // root 自己没有定位:减去它在同一个 offsetParent 里的位置。
    x -= root.offsetLeft + root.clientLeft;
    y -= root.offsetTop + root.clientTop;
  }
  return { x, y, width: element.offsetWidth, height: element.offsetHeight };
}

export function sameRect(a: Rect | undefined, b: Rect | undefined): boolean {
  return (
    a === b ||
    (a !== undefined && b !== undefined && a.x === b.x && a.y === b.y && a.width === b.width && a.height === b.height)
  );
}

export function isDisabled(element: Element): boolean {
  return (
    element.hasAttribute("data-disabled") ||
    element.hasAttribute("disabled") ||
    element.getAttribute("aria-disabled") === "true"
  );
}

export function isSelected(element: Element): boolean {
  return element.hasAttribute("data-selected");
}

const CONTEXT_ATTRIBUTES = ["data-zx-theme", "data-zx-size", "data-zx-radius"];
/** 每个节点上由 `inheritContext` 写的名字;节点自己带着的不覆盖。 */
const inherited = new WeakMap<Element, Set<string>>();

/** portal 出去的节点不在 `source` 的子树里:主题、尺寸、圆角、强调色和书写方向照抄 `source` 所在处。 */
export function inheritContext(target: HTMLElement, source: Element): void {
  let owned = inherited.get(target);
  if (!owned) inherited.set(target, (owned = new Set()));
  for (const name of CONTEXT_ATTRIBUTES) {
    if (!owned.has(name) && target.hasAttribute(name)) continue;
    const value = source.closest(`[${name}]`)?.getAttribute(name);
    if (value == null) {
      target.removeAttribute(name);
      owned.delete(name);
    } else {
      target.setAttribute(name, value);
      owned.add(name);
    }
  }
  const style = getComputedStyle(source);
  if (owned.has("--zx-accent") || !target.style.getPropertyValue("--zx-accent")) {
    target.style.setProperty("--zx-accent", style.getPropertyValue("--zx-accent"));
    owned.add("--zx-accent");
  }
  if (owned.has("dir") || !target.hasAttribute("dir")) {
    target.dir = style.direction;
    owned.add("dir");
  }
}

/** `root` 里匹配 `selector` 的项,不含嵌套在另一个带 `marker` 属性的容器里的。 */
export function queryItems(root: HTMLElement, selector: string, marker: string): HTMLElement[] {
  const items: HTMLElement[] = [];
  for (const item of root.querySelectorAll<HTMLElement>(selector)) {
    if (item.closest(`[${marker}]`) === root) items.push(item);
  }
  return items;
}

export function part(root: HTMLElement, name: string): HTMLElement | null {
  return root.querySelector<HTMLElement>(`:scope > [data-part="${name}"]`);
}

/** 这些属性一变,项的几何或选中状态就可能变了。 */
export const layoutAttributes = [
  "data-selected",
  "data-disabled",
  "disabled",
  "aria-disabled",
  "hidden",
];
