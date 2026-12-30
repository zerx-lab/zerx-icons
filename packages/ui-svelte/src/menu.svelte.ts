/** 菜单类组件共用的状态辅助。 */
import { untrack } from "svelte";

/** 弹层退场期间沿用打开时的值:清空查询、换了值都不让正在淡出的内容跟着变。在组件初始化时调用。 */
export function heldWhileClosed<T>(value: () => T, open: () => boolean): { readonly current: T } {
  let held = untrack(value);
  const current = $derived.by(() => {
    if (open()) held = value();
    return held;
  });
  return {
    get current() {
      return current;
    },
  };
}
