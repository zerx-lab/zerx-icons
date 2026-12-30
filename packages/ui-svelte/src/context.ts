/** 组件之间的上下文。随组件变化的值一律用 getter,读的一方才能响应。 */
import type { AccordionContext, AccordionItemContext } from "./accordion";
import type { BreadcrumbContext } from "./breadcrumb";
import type { Revision } from "./revision.svelte";
import type { SidebarGroupValue, SidebarInternalValue } from "./sidebar";
import type { ToolbarContext, ToolbarGroupValue } from "./toolbar";
import type { AutocompleteRows } from "@zerx-ui/core/autocomplete";
import type { CardGroupOptions } from "@zerx-ui/core/card";
import type { ComboboxRows, ListController, ListItemData } from "@zerx-ui/core/combobox";
import type { CommandMenuItemData, CommandMenuSection } from "@zerx-ui/core/command-menu";
import type { ContextMenuState } from "@zerx-ui/core/context-menu";
import type { SelectItemData } from "@zerx-ui/core/select";
import type { Menu, MenuSize } from "@zerx-ui/core/menu";
import type { DialogIds } from "@zerx-ui/core/dialog";
import type { NumberFieldOptions } from "@zerx-ui/core/number-field";
import type { TabsSize } from "@zerx-ui/core/tabs";
import type { TooltipScope } from "@zerx-ui/core/tooltip";
import { getContext, setContext, type Snippet } from "svelte";
import type { NumberFieldInputOwnProps } from "./number-field";

interface Context<T> {
  /** 返回传入的值。 */
  set(value: T): T;
  get(): T | undefined;
  /** 缺少外层组件时抛错。 */
  require(part: string): T;
}

function context<T>(name: string, parent: string): Context<T> {
  const key = Symbol(name);
  const get = (): T | undefined => getContext<T | undefined>(key);
  return {
    set(value) {
      return setContext(key, value);
    },
    get,
    require(part) {
      const value = get();
      if (value === undefined) throw new Error(`${part} 必须放在 ${parent} 里`);
      return value;
    },
  };
}

/**
 * 所在表面层级的 getter;对话框、弹层和侧栏向后代提供抬高后的值。
 * 没有时是页面(第 1 层,与 core 里 `substrate` 的默认值一致)。
 */
export const surfaceContext = context<() => number>("zx-surface", "");

export interface DialogContext {
  readonly open: boolean;
  readonly modal: boolean;
  readonly ids: DialogIds;
  setOpen: (open: boolean) => void;
}

export const dialogContext = context<DialogContext>("zx-dialog", "Dialog");

export const tooltipContext = context<TooltipScope>("zx-tooltip", "TooltipProvider");

/** 一个菜单(根或子菜单)的开合状态,给它的 trigger 与弹层用。 */
export interface MenuOwner {
  readonly menu: Menu;
  readonly id: string;
  readonly open: boolean;
  readonly disabled: boolean;
  readonly size: MenuSize | undefined;
  setOpen: (open: boolean) => void;
}

export const menuOwnerContext = context<MenuOwner>("zx-menu-owner", "DropdownMenu 或 DropdownSub");

/** 行所在的面板(弹层或常驻面板)。 */
export interface MenuPanelContext {
  /** 面板里子菜单的父级。 */
  readonly menu: Menu;
  readonly multiple: boolean;
  readonly size: MenuSize | undefined;
  /** 弹层的打开状态;常驻面板是 `undefined`。 */
  readonly open: boolean | undefined;
}

export const menuPanelContext = context<MenuPanelContext>("zx-menu-panel", "Dropdown 或 DropdownContent");

export const shortcutPlatformContext = context<() => boolean | undefined>("zx-shortcut-platform", "ShortcutPlatform");

export const inputGroupContext = context<true>("zx-input-group", "InputGroup");

export interface NumberFieldContext {
  readonly options: NumberFieldOptions;
  readonly inputId: string;
  readonly input: NumberFieldInputOwnProps;
  /** `NumberFieldInput` 登记使用者的按键处理。 */
  onInputKeyDown?: (event: KeyboardEvent) => void;
}

export const numberFieldContext = context<NumberFieldContext>("zx-number-field", "NumberField");

/** 复选组给行的选中值。 */
export const checkboxGroupContext = context<{ readonly value: readonly string[] }>("zx-checkbox-group", "CheckboxGroup");

export interface RadioGroupContext {
  readonly value: string | undefined;
  /** 没有表单字段时是 `undefined`,行不渲染原生 radio。 */
  readonly name: string | undefined;
  readonly required: boolean;
  /** 行挂载时告知组,行为要 update 一次才同步得到它的原生 radio。 */
  itemMounted: () => void;
}

export const radioGroupContext = context<RadioGroupContext>("zx-radio-group", "RadioGroup");

export interface TabsContext {
  readonly value: string | undefined;
  readonly baseId: string;
  readonly activeLabel: boolean;
  readonly size: TabsSize | undefined;
  setValue: (value: string) => void;
  /** 非受控且没给初值时记下第一个 tab,不触发 `onValueChange`。 */
  setFallback: (value: string) => void;
}

export const tabsContext = context<TabsContext>("zx-tabs", "Tabs");

/** `TabsItem` 挂载时告知所在的列表。 */
export const tabsListContext = context<() => void>("zx-tabs-list", "TabsList");

/** 所在 `CardGroup` 的选项。 */
export const cardGroupContext = context<() => CardGroupOptions>("zx-card-group", "CardGroup");

/** 卡片标题的 id,覆盖元素用它做可访问名称。 */
export const cardTitleContext = context<string>("zx-card-title", "Card");

/** `BannerDescription` 挂载与卸载时告诉横幅。 */
export const bannerDescribedContext = context<(described: boolean) => void>("zx-banner-described", "Banner");

export interface ThinkingStepsContext {
  readonly open: boolean;
  readonly running: boolean;
  readonly panelId: string;
  toggle: () => void;
}

export const thinkingStepsContext = context<ThinkingStepsContext>("zx-thinking-steps", "ThinkingSteps");

/** 读者是否停在对话末尾,给回到底部按钮用。 */
export const messageScrollerContext = context<{ readonly atEnd: boolean }>("zx-message-scroller", "MessageScroller");

/* ── 菜单类组件 ── */

export const contextMenuContext = context<ContextMenuState>("zx-context-menu", "ContextMenu");

/** 一个登记过的 `SelectItem`;`node` 用来按显示顺序排。 */
export interface SelectEntry extends SelectItemData<Snippet> {
  readonly node: Node;
}

export interface SelectContext {
  readonly value: string;
  readonly initial: string;
  readonly name: string | undefined;
  readonly required: boolean;
  setValue: (value: string) => void;
  register: (entry: SelectEntry) => () => void;
  find: (value: string) => SelectEntry | undefined;
  items: () => SelectEntry[];
}

export const selectContext = context<SelectContext>("zx-select", "Select");

/** 在这里面的 `SelectItem` 只登记数据,不渲染行。 */
export const selectCollectContext = context<true>("zx-select-collect", "SelectContent");

/** 分组标题的 id。 */
export const selectGroupContext = context<string>("zx-select-group", "SelectGroup");

export interface ComboboxContext {
  readonly controller: ListController;
  readonly id: string;
  readonly open: boolean;
  setOpen: (open: boolean) => void;
  readonly size: MenuSize | undefined;
  readonly disabled: boolean;
  readonly items: readonly ListItemData<Snippet>[];
  readonly multiple: boolean;
  readonly selected: string[];
  setSelected: (selected: string[]) => void;
  readonly initial: string[];
  /** 正在改的框内文字;`null` 显示选中项标签。 */
  readonly draft: string | null;
  setDraft: (draft: string | null) => void;
  readonly query: string;
  setQuery: (query: string) => void;
  readonly filter: ((item: ListItemData<Snippet>, query: string) => boolean) | undefined;
  readonly onCreate: ((query: string) => ListItemData<Snippet> | void) | undefined;
  readonly createLabel: (query: string) => string;
  readonly hideSelected: boolean;
  readonly name: string | undefined;
  readonly required: boolean;
}

export const comboboxContext = context<ComboboxContext>("zx-combobox", "Combobox");

export const comboboxRowsContext = context<{ readonly current: ComboboxRows<Snippet> }>(
  "zx-combobox-rows",
  "ComboboxContent",
);

export interface AutocompleteContext {
  readonly controller: ListController;
  readonly id: string;
  readonly open: boolean;
  setOpen: (open: boolean) => void;
  /** 弹层实际渲染着。 */
  readonly shown: boolean;
  /** `AutocompleteEmpty` 显示内容。 */
  readonly empty: boolean;
  readonly size: MenuSize | undefined;
  readonly disabled: boolean;
  readonly loading: boolean;
  readonly items: readonly ListItemData<Snippet>[];
  readonly value: string;
  setValue: (value: string) => void;
  /** 框里显示的文字(输入法组合中的文字也算)。 */
  readonly text: string;
  setDraft: (draft: string | null) => void;
  readonly completion: string | null;
  readonly rows: AutocompleteRows<Snippet>;
}

export const autocompleteContext = context<AutocompleteContext>("zx-autocomplete", "Autocomplete");

export interface CommandMenuContext {
  readonly id: string;
  readonly items: readonly CommandMenuItemData<Snippet>[];
  readonly sections: CommandMenuSection<CommandMenuItemData<Snippet>>[];
  /** 框里显示的文字。 */
  readonly text: string;
  /** 高亮行的 `value`。 */
  readonly active: string | null;
  /** 有页签行。 */
  readonly tabs: boolean;
  setTabs: (tabs: boolean) => void;
  readonly inDialog: boolean;
  pick: (value: string) => void;
}

export const commandMenuContext = context<CommandMenuContext>("zx-command-menu", "CommandMenu");

/** `CommandMenuDialog` 给里面的 `CommandMenu` 的关闭函数。 */
export const commandDialogContext = context<() => void>("zx-command-dialog", "CommandMenuDialog");

/* ── 导航类组件 ── */

export const accordionContext = context<AccordionContext>("zx-accordion", "Accordion 或 AccordionGroup");

export const accordionItemContext = context<AccordionItemContext>("zx-accordion-item", "AccordionItem");

export const toolbarContext = context<ToolbarContext>("zx-toolbar", "Toolbar");

/** 没给 `type` 的组是 `null`。 */
export const toolbarGroupContext = context<{ readonly current: ToolbarGroupValue | null }>(
  "zx-toolbar-group",
  "ToolbarGroup",
);

export const breadcrumbContext = context<BreadcrumbContext>("zx-breadcrumb", "Breadcrumb");

/** `BreadcrumbEllipsis` 告诉所在的按钮自己在不在。 */
export const breadcrumbCrumbContext = context<(ellipsis: boolean) => void>("zx-breadcrumb-crumb", "BreadcrumbButton");

export const sidebarContext = context<SidebarInternalValue>("zx-sidebar", "SidebarProvider");

/** 不可折叠的组是 `null`。 */
export const sidebarGroupContext = context<{ readonly current: SidebarGroupValue | null }>(
  "zx-sidebar-group",
  "SidebarGroup",
);

/** 所在 `SidebarMenu` 的行计数。 */
export const sidebarMenuContext = context<Revision>("zx-sidebar-menu", "SidebarMenu");

/** `Table` 给行的选中状态。 */
export const tableSelectionContext = context<(index: number) => boolean>("zx-table-selection", "Table");
