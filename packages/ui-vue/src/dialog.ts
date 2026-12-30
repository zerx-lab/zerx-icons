// 表单对话框与设置对话框的组合写法要用到的 core 部分。
export {
  DIALOG_SCROLLABLE,
  DIALOG_SETTINGS,
  DIALOG_SR_ONLY,
  dialogFormAttrs,
  dialogFormBehavior,
  dialogScrollAttrs,
  dialogSettingsAttrs,
  dialogSubmitShortcut,
} from "@zerx-ui/core/dialog";
export type { DialogPosition, DialogSettingsPart, DialogSize } from "@zerx-ui/core/dialog";
export type { DialogCloseProps, DialogContentProps, DialogProps, DialogTriggerProps } from "./dialog.props.ts";
export { default as Dialog } from "./Dialog.vue";
export { default as DialogClose } from "./DialogClose.vue";
export { default as DialogContent } from "./DialogContent.vue";
export { default as DialogDescription } from "./DialogDescription.vue";
export { default as DialogFooter } from "./DialogFooter.vue";
export { default as DialogHeader } from "./DialogHeader.vue";
export { default as DialogTitle } from "./DialogTitle.vue";
export { default as DialogTrigger } from "./DialogTrigger.vue";
