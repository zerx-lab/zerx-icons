import { untrack } from "svelte";

/**
 * 子部件的改动计数。Svelte 不会整体重渲染,部件增删或状态变化后要让外层行为 `update`:
 * 行为的选项里读 `current`,改动落到 DOM 后它就会再跑一次。
 */
export function createRevision(): {
  readonly current: number;
  /** 在子部件初始化时调用:挂载、卸载和 `read` 读到的值变化时各记一次。 */
  track: (read?: () => unknown) => void;
} {
  let count = $state(0);
  const bump = () =>
    untrack(() => {
      count += 1;
    });
  return {
    get current() {
      return count;
    },
    track(read) {
      $effect(() => {
        read?.();
        bump();
        return bump;
      });
    },
  };
}

export type Revision = ReturnType<typeof createRevision>;
