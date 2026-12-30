import type { DialogIds, DialogPosition, DialogSize } from "@zerx-ui/core/dialog";
import { inject, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";

export const dialogProps = {
  /** 受控的打开状态,可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: Boolean,
  /** 困住焦点、锁定页面滚动,并对读屏隐藏页面其余部分。 */
  modal: { type: Boolean, default: true },
};

/** `DialogTrigger` 与 `DialogClose`。 */
export const dialogActionProps = {
  /** 把行为合并到唯一子元素上,不另外渲染按钮。 */
  asChild: Boolean,
};

export const dialogContentProps = {
  size: String as PropType<DialogSize>,
  position: String as PropType<DialogPosition>,
  showCloseButton: { type: Boolean, default: true },
  /** 画在最近的已定位祖先内;通常配合 `:modal="false"`。 */
  contained: Boolean,
};

export type DialogProps = ExtractPublicPropTypes<typeof dialogProps>;
export type DialogTriggerProps = ExtractPublicPropTypes<typeof dialogActionProps>;
export type DialogCloseProps = ExtractPublicPropTypes<typeof dialogActionProps>;
export type DialogContentProps = ExtractPublicPropTypes<typeof dialogContentProps>;

export interface DialogContext {
  open: () => boolean;
  modal: () => boolean;
  ids: DialogIds;
  setOpen: (open: boolean) => void;
}

export const dialogKey: InjectionKey<DialogContext> = Symbol("zx-dialog");

export function useDialog(): DialogContext {
  const context = inject(dialogKey, null);
  if (!context) throw new Error("Dialog 的部件必须放在 <Dialog> 里");
  return context;
}
