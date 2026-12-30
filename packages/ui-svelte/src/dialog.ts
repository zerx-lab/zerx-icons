import type { DialogPosition, DialogSize } from "@zerx-ui/core/dialog";
import type { Snippet } from "svelte";
import type { HTMLAttributes, HTMLButtonAttributes } from "svelte/elements";
import type { ChildProps } from "./adapter.svelte";

export {
  DIALOG_SETTINGS,
  DIALOG_SR_ONLY,
  dialogScrollAttrs,
  dialogSettingsAttrs,
} from "@zerx-ui/core/dialog";
export { default as Dialog } from "./Dialog.svelte";
export { default as DialogClose } from "./DialogClose.svelte";
export { default as DialogContent } from "./DialogContent.svelte";
export { default as DialogDescription } from "./DialogDescription.svelte";
export { default as DialogFooter } from "./DialogFooter.svelte";
export { default as DialogHeader } from "./DialogHeader.svelte";
export { default as DialogTitle } from "./DialogTitle.svelte";
export { default as DialogTrigger } from "./DialogTrigger.svelte";
export type { DialogPosition, DialogSize };

export interface DialogProps {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  /** 默认 `true`。 */
  modal?: boolean;
  children?: Snippet;
}

export type DialogTriggerProps = HTMLButtonAttributes & {
  /** 代替默认按钮:把收到的属性展开到唯一子元素上。 */
  child?: Snippet<[ChildProps]>;
  ref?: HTMLButtonElement | null;
};

export type DialogCloseProps = DialogTriggerProps;

export type DialogContentProps = HTMLAttributes<HTMLDivElement> & {
  /** 默认 `sm`。 */
  size?: DialogSize;
  /** 默认 `center`。 */
  position?: DialogPosition;
  /** 默认 `true`。 */
  showCloseButton?: boolean;
  contained?: boolean;
  ref?: HTMLDivElement | null;
};

export type DialogHeaderProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };
export type DialogFooterProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };
export type DialogTitleProps = HTMLAttributes<HTMLHeadingElement> & { ref?: HTMLHeadingElement | null };
export type DialogDescriptionProps = HTMLAttributes<HTMLParagraphElement> & { ref?: HTMLParagraphElement | null };
