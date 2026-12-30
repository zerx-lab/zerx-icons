import { keepExiting, type ListEntry } from "@zerx-ui/core/primitives/layout";

/**
 * 删掉的项继续渲染(`exiting`)直到调用 `remove(key)`。在组件初始化时调用;`keyOf` 要是稳定的函数。
 */
export function createExiting<T>(
  items: () => readonly T[],
  keyOf: (item: T) => string,
): { readonly entries: readonly ListEntry<T>[]; remove: (key: string) => void } {
  let previous: ListEntry<T>[] = [];
  let removals = $state(0);
  const entries = $derived.by(() => {
    void removals;
    previous = keepExiting(previous, items(), keyOf);
    return previous;
  });
  return {
    get entries() {
      return entries;
    },
    remove(key) {
      previous = previous.filter((entry) => entry.key !== key || !entry.exiting);
      removals++;
    },
  };
}
