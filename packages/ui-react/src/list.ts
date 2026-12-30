import { keepExiting, type ListEntry } from "@zerx-ui/core/primitives/layout";
import { useCallback, useState } from "react";

/**
 * 删掉的项继续渲染(`exiting`)直到调用 `remove(key)`。`keyOf` 要是稳定的函数。
 */
export function useExiting<T>(items: readonly T[], keyOf: (item: T) => string) {
  const [state, setState] = useState(() => ({ items, entries: keepExiting<T>([], items, keyOf) }));
  // 按内容比较:调用方每次渲染给一个新数组也不会反复重置。
  if (state.items.length !== items.length || state.items.some((item, index) => item !== items[index])) {
    setState({ items, entries: keepExiting(state.entries, items, keyOf) });
  }
  const remove = useCallback((key: string) => {
    setState((current) => ({
      items: current.items,
      entries: current.entries.filter((entry) => entry.key !== key || !entry.exiting),
    }));
  }, []);
  return [state.entries as readonly ListEntry<T>[], remove] as const;
}
