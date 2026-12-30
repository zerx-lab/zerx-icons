import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import type { Behavior } from "../src/behavior.ts";
import { thinkingStepBehavior, thinkingStepsPanelBehavior } from "../src/components/thinking-steps.ts";
import { createManualClock, setClock, setReducedMotion, type ManualClock } from "../src/motion.ts";

/** 只实现两个行为用到的那部分:`hidden` 的祖先里量到 0,像素高度以样式为准。 */
class Node {
  style: Record<string, string> = {};
  hidden = false;
  inert = false;
  parent: Node | null = null;
  readonly children: Node[] = [];

  constructor(
    readonly part: string,
    private readonly natural = 0,
  ) {}

  append(...children: Node[]): this {
    for (const child of children) child.parent = this;
    this.children.push(...children);
    return this;
  }

  get rendered(): boolean {
    return !this.hidden && (this.parent?.rendered ?? true);
  }

  get offsetHeight(): number {
    if (!this.rendered) return 0;
    const height = this.style.height;
    if (height?.endsWith("px")) return Number.parseFloat(height);
    return this.natural || this.children.reduce((sum, child) => sum + child.offsetHeight, 0);
  }

  querySelector(selector: string): Node | null {
    const name = /data-part="([^"]+)"/.exec(selector)?.[1];
    return this.children.find((child) => child.part === name) ?? null;
  }

  setAttribute(): void {}
  removeAttribute(): void {}
}

/** 浏览器在每帧布局后投递尺寸变化;第一次观察也投递。 */
const observers = new Set<Observer>();

class Observer {
  private readonly sizes = new Map<Node, number>();

  constructor(private readonly callback: () => void) {
    observers.add(this);
  }

  observe(node: Node): void {
    this.sizes.set(node, -1);
  }

  disconnect(): void {
    this.sizes.clear();
  }

  deliver(): void {
    let changed = false;
    for (const [node, size] of this.sizes) {
      if (node.offsetHeight === size) continue;
      this.sizes.set(node, node.offsetHeight);
      changed = true;
    }
    if (changed) this.callback();
  }
}

const original = globalThis.ResizeObserver;
let clock: ManualClock;

beforeAll(() => {
  globalThis.ResizeObserver = Observer as unknown as typeof ResizeObserver;
  setReducedMotion(false);
});

afterAll(() => {
  globalThis.ResizeObserver = original;
  setReducedMotion(null);
  setClock(null);
});

function frames(count: number, sample: () => void = () => {}): void {
  for (let i = 0; i < count; i++) {
    // 17ms 一帧:避开正好落在时长终点上的帧,两次运行的浮点误差不会影响结果。
    clock.advance(17, 17);
    for (const observer of observers) observer.deliver();
    sample();
  }
}

type Order = "children-first" | "parent-first";

/** 挂一个两步的面板,按给定顺序建行为;返回逐帧记录。 */
function run(order: Order, open: boolean) {
  clock = createManualClock();
  setClock(clock);
  observers.clear();
  const bodies = [new Node("body", 40), new Node("body", 60)];
  const steps = bodies.map((body) => new Node("step").append(new Node("collapse-content").append(body)));
  const panel = new Node("panel").append(new Node("collapse-content").append(...steps));

  const createSteps = () => steps.map((step) => thinkingStepBehavior(step as unknown as HTMLElement));
  const createPanel = () => thinkingStepsPanelBehavior(panel as unknown as HTMLElement, { open });
  // React 先建子节点的行为,Vue 先建父节点的。
  let handle: Behavior<{ open: boolean }>;
  if (order === "parent-first") {
    handle = createPanel();
    createSteps();
  } else {
    createSteps();
    handle = createPanel();
  }

  const trace: string[] = [];
  const sample = () => {
    const read = (step: Node, i: number) => `${step.offsetHeight.toFixed(2)}:${Number(bodies[i]?.style.opacity).toFixed(2)}`;
    trace.push(steps.map(read).join(" "));
  };
  frames(60, sample);
  const openedAt = trace.length;
  if (!open) {
    handle.update({ open: true });
    frames(60, sample);
  }
  return { trace, openedAt, steps };
}

describe("thinking steps entrance", () => {
  for (const open of [false, true]) {
    test(`creation order does not change the result (panel ${open ? "open" : "closed"} at mount)`, () => {
      expect(run("parent-first", open).trace).toEqual(run("children-first", open).trace);
    });
  }

  test("steps in a closed panel grow on first open", () => {
    const { trace, openedAt, steps } = run("parent-first", false);
    const heights = trace.slice(openedAt).map((frame) => Number.parseFloat(frame));
    expect(heights.some((height) => height > 0 && height < 40)).toBe(true);
    expect(steps.map((step) => step.style.height)).toEqual(["auto", "auto"]);
  });
});
