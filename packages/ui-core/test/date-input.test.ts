import { describe, expect, test } from "bun:test";
import { dateInputBehavior, discardDateDraft, type DateInputOptions } from "../src/components/date-picker.ts";

/** 行为只用到这几个成员,不需要 DOM。 */
class FakeInput extends EventTarget {
  value = "";
  private readonly names = new Set<string>();
  setAttribute(name: string): void {
    this.names.add(name);
  }
  removeAttribute(name: string): void {
    this.names.delete(name);
  }
  hasAttribute(name: string): boolean {
    return this.names.has(name);
  }
  toggleAttribute(): void {}
  select(): void {}
  closest(): null {
    return null;
  }
}

function setup() {
  const input = new FakeInput();
  const commits: string[] = [];
  const options: DateInputOptions = {
    text: "Dec 30, 2026",
    open: true,
    onOpenChange: () => {},
    onDraft: () => {},
    onCommit: (text) => commits.push(text),
    popup: () => null,
  };
  const element = input as unknown as HTMLInputElement;
  const behavior = dateInputBehavior(element, options);
  const type = (text: string) => {
    input.value = text;
    input.dispatchEvent(new Event("input"));
  };
  const close = () => behavior.update({ ...options, open: false });
  return { input, element, commits, type, close };
}

describe("日期输入框的草稿", () => {
  test("弹层关上时提交草稿", () => {
    const { commits, type, close } = setup();
    type("mar 2");
    close();
    expect(commits).toEqual(["mar 2"]);
  });

  test("在日历里点了当前值之后,旧草稿不再提交", () => {
    const { input, element, commits, type, close } = setup();
    type("mar 2");
    discardDateDraft(element);
    close();
    expect(commits).toEqual([]);
    expect(input.value).toBe("Dec 30, 2026");
  });
});
