import { headingsBehavior, type TocItem } from "@zerx-ui/core/table-of-contents";
import type { Attachment } from "svelte/attachments";
import { behavior } from "./adapter.svelte";

/**
 * 从标题读出目录条目,内容变化时更新。把 `attach` 挂到装着标题的元素上
 * (`{@attach headings.attach}`),条目在 `items`。
 */
export function useHeadings(selector?: () => string | undefined): {
  readonly items: TocItem[];
  attach: Attachment<Element>;
} {
  let items = $state.raw<TocItem[]>([]);
  const attach = behavior(headingsBehavior, () => ({
    selector: selector?.(),
    onChange: (next: TocItem[]) => {
      items = next;
    },
  }));
  return {
    get items() {
      return items;
    },
    attach,
  };
}
