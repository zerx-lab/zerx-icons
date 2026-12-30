import type { Attachment } from "svelte/attachments";
import { on } from "svelte/events";

/**
 * 文本框与 `value` 的对接,Input、Textarea、InputField 共用。不把 `value` 直接绑在元素上:
 * 输入法组字期间不能改写内容。`value` 返回 `undefined` 时是非受控,不写元素。
 */
export function textValue(
  value: () => string | undefined,
  commit: (next: string) => void,
): Attachment<HTMLInputElement | HTMLTextAreaElement> {
  return (node) => {
    let composing = false;
    function sync(): void {
      const next = value();
      if (next !== undefined && !composing && node.value !== next) node.value = next;
    }
    const listeners = [
      on(node, "input", () => {
        commit(node.value);
        // 父级没接受这次改动时退回它的值。
        sync();
      }),
      on(node, "compositionstart", () => {
        composing = true;
      }),
      on(node, "compositionend", () => {
        composing = false;
        sync();
      }),
    ];
    $effect(sync);
    return () => {
      for (const off of listeners) off();
    };
  };
}
