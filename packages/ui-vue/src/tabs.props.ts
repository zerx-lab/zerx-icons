import type { TabsSize } from "@zerx-ui/core/tabs";
import { inject, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";

export const tabsProps = {
  /** 受控的选中项,可用 `v-model:value`。 */
  value: String,
  defaultValue: String,
  activeLabel: Boolean,
  size: String as PropType<TabsSize>,
};

export const tabsListProps = {
  ariaLabel: String,
};

/** 图标走 `icon` 插槽。 */
export const tabsItemProps = {
  value: { type: String, required: true as const },
  label: { type: String, required: true as const },
};

export const tabsPanelProps = {
  value: { type: String, required: true as const },
};

export type TabsProps = ExtractPublicPropTypes<typeof tabsProps>;
export type TabsListProps = ExtractPublicPropTypes<typeof tabsListProps>;
export type TabsItemProps = ExtractPublicPropTypes<typeof tabsItemProps>;
export type TabsPanelProps = ExtractPublicPropTypes<typeof tabsPanelProps>;

export interface TabsContext {
  value: () => string | undefined;
  setValue: (value: string) => void;
  /** 非受控且没给初值时记下第一个 tab,不触发 `valueChange`。 */
  setFallback: (value: string) => void;
  baseId: string;
  activeLabel: () => boolean;
  size: () => TabsSize | undefined;
}

export const tabsKey: InjectionKey<TabsContext> = Symbol("zx-tabs");

export function useTabs(): TabsContext {
  const context = inject(tabsKey, null);
  if (!context) throw new Error("TabsList、TabsItem、TabsPanel 要放在 Tabs 里");
  return context;
}
