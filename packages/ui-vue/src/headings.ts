import { headingsBehavior, type TocItem } from "@zerx-ui/core/table-of-contents";
import { shallowRef, toValue, watchPostEffect, type ComponentPublicInstance, type MaybeRefOrGetter, type ShallowRef } from "vue";
import { useBehavior } from "./adapter.ts";

/**
 * 从 `container` 里的标题读出目录条目,内容变化时更新。在 `setup` 里调用。
 * `container` 可以直接传 `useTemplateRef` 的结果。
 */
export function useHeadings(
  container: MaybeRefOrGetter<Element | ComponentPublicInstance | null | undefined>,
  selector?: MaybeRefOrGetter<string | undefined>,
): Readonly<ShallowRef<TocItem[]>> {
  const items = shallowRef<TocItem[]>([]);
  const onChange = (next: TocItem[]): void => {
    items.value = next;
  };
  const headings = useBehavior(headingsBehavior, () => ({ selector: toValue(selector), onChange }));
  watchPostEffect(() => headings.ref(toValue(container) ?? null));
  return items;
}
