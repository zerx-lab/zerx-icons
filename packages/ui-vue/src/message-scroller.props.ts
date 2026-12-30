import type { ExtractPublicPropTypes, InjectionKey, Ref } from "vue";

export const messageScrollerProps = {
  /** 默认 `true`。 */
  autoScroll: { type: Boolean, default: undefined },
  /** 锚点行上方保留的上一条消息像素数,默认 16。 */
  peek: Number,
  /** 滚动区域的无障碍名称。 */
  label: String,
};

export const messageScrollerContentProps = {
  /** 回复流式到达时标记忙碌。 */
  busy: Boolean,
};

export const messageScrollerItemProps = {
  /** 一轮对话的开头;新出现时滑到视图顶部。 */
  anchor: Boolean,
};

export const messageScrollerButtonProps = {
  label: String,
};

export type MessageScrollerProps = ExtractPublicPropTypes<typeof messageScrollerProps>;
export type MessageScrollerContentProps = ExtractPublicPropTypes<typeof messageScrollerContentProps>;
export type MessageScrollerItemProps = ExtractPublicPropTypes<typeof messageScrollerItemProps>;

/** `MessageScroller` 的模板 ref 上能拿到的方法。 */
export interface MessageScrollerHandle {
  scrollToEnd(): void;
}

export const atEndKey: InjectionKey<Readonly<Ref<boolean>>> = Symbol("zx-scroller-at-end");
