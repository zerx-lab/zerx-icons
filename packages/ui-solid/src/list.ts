import { keepExiting, type ListEntry } from "@zerx-ui/core/primitives/layout";
import { createComputed, createMemo, createSignal, on, untrack, type Accessor } from "solid-js";

export interface ExitingList<T> {
  /** 渲染顺序的键,含退场中的项。交给 `<For>`:键还在,节点就留着。 */
  keys: Accessor<string[]>;
  /** 某个键当前的项,在 `<For>` 的回调里取。 */
  entry: (key: string) => Accessor<ListEntry<T>>;
  /** 某个键在未退场项里的序号;退场中的项取它后面那一项的序号。 */
  position: (key: string) => number;
  /** 退场播完后调用。 */
  remove: (key: string) => void;
}

/** 删掉的项继续渲染(`exiting`)直到调用 `remove(key)`。 */
export function createExiting<T>(items: Accessor<readonly T[]>, keyOf: (item: T) => string): ExitingList<T> {
  const [entries, setEntries] = createSignal(keepExiting<T>([], untrack(items), keyOf));
  // 要赶在渲染之前:行为的 `update` 读 DOM 时节点已经带上新状态。
  createComputed(on(items, (next) => setEntries((current) => keepExiting(current, next, keyOf)), { defer: true }));
  const keys = createMemo(() => entries().map((entry) => entry.key));
  const byKey = createMemo(() => new Map(entries().map((entry) => [entry.key, entry])));
  const positions = createMemo(() => {
    let index = 0;
    return new Map(entries().map((entry) => [entry.key, entry.exiting ? index : index++]));
  });
  return {
    keys,
    entry: (key) => {
      // 行销毁的过程中键可能已经没了,沿用最后一次的值。
      let last = untrack(byKey).get(key) as ListEntry<T>;
      return () => (last = byKey().get(key) ?? last);
    },
    position: (key) => positions().get(key) ?? 0,
    remove: (key) => setEntries((current) => current.filter((entry) => entry.key !== key || !entry.exiting)),
  };
}
