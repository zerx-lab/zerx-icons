/** dropdown、select、combobox、autocomplete、context-menu 共用的根状态与小工具。 */
import { createMenu, type Menu, type MenuSize } from "@zerx-ui/core/menu";
import { computed, shallowRef, useId, type FunctionalComponent, type VNode } from "vue";
import { useControllable } from "./adapter.ts";

export interface MenuRootState {
  menu: Menu;
  /** 行为的选项里读它:每次开合请求后都会再 `update` 一次。 */
  open: () => boolean;
  setOpen: (open: boolean) => void;
  id: string;
  size: () => MenuSize | undefined;
  disabled: () => boolean;
}

/** 在 `setup` 里调用。 */
export function useMenuRootState(
  props: {
    open?: boolean | undefined;
    defaultOpen?: boolean | undefined;
    size?: MenuSize | undefined;
    disabled?: boolean | undefined;
  },
  onOpenChange: (open: boolean) => void,
  menu: Menu = createMenu(),
): MenuRootState {
  const current = useControllable<boolean>(() => props.open, props.defaultOpen ?? false, onOpenChange);
  // 行为请求开合时会先改自己的状态;受控方不接受时要靠一次 `update` 还原。
  const requests = shallowRef(0);
  return {
    menu,
    open: () => {
      void requests.value;
      return current.value;
    },
    setOpen: (next) => {
      current.value = next;
      requests.value++;
    },
    id: useId(),
    size: () => props.size,
    disabled: () => props.disabled === true,
  };
}

/** 弹层退场期间沿用打开时的值:清空查询、换了值都不让正在淡出的内容跟着变。 */
export function useHeldWhileClosed<T>(value: () => T, open: () => boolean): () => T {
  const held = computed<T>((previous) => (open() || previous === undefined ? value() : previous));
  return () => held.value;
}

/** 渲染一个收集来的插槽函数;插槽函数每次都是新的,直接当组件用会不停重建节点。 */
export const SlotOutlet: FunctionalComponent<{ render: () => VNode[] }> = (props) => props.render();
SlotOutlet.props = ["render"];
