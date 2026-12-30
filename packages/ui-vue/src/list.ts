/** 列表项删掉后留到退场播完,React 版 `list.ts` 的对应物。 */
import { keepExiting, type ListEntry } from "@zerx-ui/core/primitives/layout";
import { shallowRef, watch, type ShallowRef } from "vue";

/** 删掉的项继续渲染(`exiting`)直到调用 `remove(key)`。在 `setup` 里调用。 */
export function useExiting<T>(
  items: () => readonly T[],
  keyOf: (item: T) => string,
): { entries: Readonly<ShallowRef<readonly ListEntry<T>[]>>; remove: (key: string) => void } {
  const entries = shallowRef<readonly ListEntry<T>[]>(keepExiting<T>([], items(), keyOf));
  // 展开一遍:原地增删的数组也能跟上。默认在渲染前执行,本次渲染就用新的列表。
  watch(
    () => [...items()],
    (next) => (entries.value = keepExiting(entries.value, next, keyOf)),
  );
  function remove(key: string): void {
    entries.value = entries.value.filter((entry) => entry.key !== key || !entry.exiting);
  }
  return { entries, remove };
}

/** 序号只数留下的项,退场的项沿用它所在位置的序号。 */
export function indexed<T>(entries: readonly ListEntry<T>[]): (ListEntry<T> & { index: number })[] {
  let index = 0;
  return entries.map((entry) => ({ ...entry, index: entry.exiting ? index : index++ }));
}
