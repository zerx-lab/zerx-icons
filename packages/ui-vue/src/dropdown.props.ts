import type { DropdownSize } from "@zerx-ui/core/dropdown";
import type { MenuAlign, MenuSide } from "@zerx-ui/core/menu";
import { inject, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";
import type { MenuRootState } from "./menu-root.ts";

export const dropdownProps = {
  ariaLabel: String,
  /** 可选行变为复选行。 */
  multiple: Boolean,
  /** 不传时继承祖先的设置。 */
  size: String as PropType<DropdownSize>,
};

export const dropdownMenuProps = {
  /** 受控的打开状态,可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: Boolean,
  disabled: Boolean,
  size: String as PropType<DropdownSize>,
};

export const dropdownTriggerProps = {
  disabled: Boolean,
  /** 指针停在 trigger 上时也打开,不移动焦点。 */
  openOnHover: Boolean,
  /** ms,默认 100。 */
  delay: Number,
  /** ms,默认 0。 */
  closeDelay: Number,
};

export const dropdownContentProps = {
  multiple: Boolean,
  side: String as PropType<MenuSide>,
  align: String as PropType<MenuAlign>,
  sideOffset: Number,
  /** 把弹层限制在该元素内,而不是整个窗口。 */
  collisionBoundary: Object as PropType<Element | null>,
  collisionPadding: Number,
  width: Number,
};

export const dropdownSubProps = {
  /** 受控的打开状态,可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: Boolean,
};

export const dropdownSubTriggerProps = {
  value: { type: String, required: true as const },
  label: { type: String, required: true as const },
  disabled: Boolean,
};

export const dropdownSubContentProps = {
  multiple: Boolean,
  sideOffset: Number,
  alignOffset: Number,
  width: Number,
};

export const dropdownSearchProps = {
  /** 受控的查询文字,可用 `v-model:value`。 */
  value: String,
  defaultValue: { type: String, default: "" },
  placeholder: { type: String, default: "Search…" },
  autoFocus: { type: Boolean, default: true },
  clearOnClose: { type: Boolean, default: true },
};

export type DropdownProps = ExtractPublicPropTypes<typeof dropdownProps>;
export type DropdownMenuProps = ExtractPublicPropTypes<typeof dropdownMenuProps>;
export type DropdownTriggerProps = ExtractPublicPropTypes<typeof dropdownTriggerProps>;
export type DropdownContentProps = ExtractPublicPropTypes<typeof dropdownContentProps>;
export type DropdownSubProps = ExtractPublicPropTypes<typeof dropdownSubProps>;
export type DropdownSubTriggerProps = ExtractPublicPropTypes<typeof dropdownSubTriggerProps>;
export type DropdownSubContentProps = ExtractPublicPropTypes<typeof dropdownSubContentProps>;
export type DropdownSearchProps = ExtractPublicPropTypes<typeof dropdownSearchProps>;

export const dropdownKey: InjectionKey<MenuRootState> = Symbol("zx-dropdown");
export const dropdownSubKey: InjectionKey<MenuRootState> = Symbol("zx-dropdown-sub");

export function useDropdown(): MenuRootState {
  const context = inject(dropdownKey, null);
  if (!context) throw new Error("DropdownTrigger 和 DropdownContent 必须放在 <DropdownMenu> 里");
  return context;
}

export function useDropdownSub(): MenuRootState {
  const context = inject(dropdownSubKey, null);
  if (!context) throw new Error("DropdownSubTrigger 和 DropdownSubContent 必须放在 <DropdownSub> 里");
  return context;
}
