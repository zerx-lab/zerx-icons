/**
 * Dialog 的框架无关部分。样式在 `styles/dialog.css`,手感记录在 `components/dialog/craft.md`。
 *
 * 状态由框架持有:`open`(受控)或 `defaultOpen`,变化经 `onOpenChange` 报告;
 * `modal` 默认 `true`;`ids = dialogIds(框架生成的 id)`;`mounted = open || held`
 * (打开时置 `held`,`onExitComplete` 里清掉)。关闭请求一律只调 `onOpenChange(false)`。
 * 经上下文下传:`open`、`modal`、`ids`、`onOpenChange`;面板另外向子树提供表面级别
 * `dialogSurface(所在表面)`,页面上的所在表面是 1。
 *
 * 标记(各框架必须一致):
 *
 * ```
 * Dialog            不渲染元素
 *
 * DialogTrigger
 * <button {...dialogTriggerAttrs({ asChild, open, ids })}>     点击 → onOpenChange(true)
 *
 * DialogContent     仅 mounted 时渲染;portal 到 document.body,`contained` 时原地渲染
 * <div {...dialogScrimAttrs({ contained, modal })}></div>      必须紧挨在面板前面
 * <div {...dialogContentAttrs(options)}>                       ← dialogContentBehavior
 *   {children}
 *   showCloseButton 时作为最后一个子节点(用本库的 Button):
 *   <Button {...dialogCloseButtonOptions} {...dialogCloseButtonAttrs()}>   点击 → 关闭
 *     close 图标
 *   </Button>
 * </div>
 *
 * DialogHeader      <div {...dialogHeaderAttrs()}>
 * DialogTitle       <h2 {...dialogTitleAttrs({ ids })}>
 * DialogDescription <p {...dialogDescriptionAttrs({ ids })}>
 * DialogFooter      <div {...dialogFooterAttrs()}>
 * DialogClose       <button {...dialogCloseAttrs({ asChild })}>          点击 → 关闭
 * ```
 *
 * - `asChild`:属性和点击处理合到唯一子元素上,不多包一层;子元素的处理函数先调,
 *   它 `preventDefault` 了就不开也不关。
 * - 对话框触发器打开时不保持按下外观;禁用的原生按钮不派发点击,所以打不开。
 * - `aria-labelledby`、`aria-describedby` 由行为按面板里实际存在的标题与说明写上,框架不要写。
 *   每个对话框都要有 `DialogTitle`;不想显示时加类 `DIALOG_SR_ONLY`,不能删。
 * - 打开时想指定焦点,在元素上写 `data-autofocus`。
 * - portal 出去的遮罩和面板由行为照抄触发器(没有就是打开前的焦点元素)处的主题、尺寸、圆角、
 *   强调色和书写方向;元素上自己写的优先。
 * - `contained`:最近的已定位祖先要设 `overflow: hidden`,并配 `modal={false}`。
 * - 嵌套对话框照常各自渲染;内层遮罩由行为改成透明。
 * - 超高内容不自带滚动,按下面的表单对话框处理。
 *
 * 表单对话框(示例与文档照做):单列字段,只有标题,字段都可空(空名称存为 "Untitled",
 * 日期默认今天),每次打开都是空表单(退场途中重开时行为会调 `form.reset()`,受控字段要自己清)。
 *
 * ```
 * <DialogContent className={DIALOG_SCROLLABLE}>
 *   <form {...dialogFormAttrs()} onSubmit>                      ← dialogFormBehavior
 *     <DialogHeader><DialogTitle/></DialogHeader>
 *     <div {...dialogScrollAttrs()}>字段</div>
 *     <DialogFooter>提交按钮:type="submit" shortcut={dialogSubmitShortcut()}</DialogFooter>
 *   </form>
 * </DialogContent>
 * ```
 *
 * 设置对话框(`with-sidebar`):`size="xl"`,类 `DIALOG_SETTINGS`。
 *
 * ```
 * <DialogContent size="xl" className={DIALOG_SETTINGS}>
 *   <div {...dialogSettingsAttrs("aside")}>   Sidebar collapsible="none",provider persist={false} shortcut={null}
 *     <div {...dialogSettingsAttrs("aside-header")}><DialogTitle/><DialogDescription className={DIALOG_SR_ONLY}/></div>
 *     <SidebarMenu focusRing={false}>
 *   </div>
 *   <div {...dialogSettingsAttrs("main")}>
 *     <div {...dialogSettingsAttrs("header")}>
 *       <div {...dialogSettingsAttrs("narrow")}><h2>Settings</h2><Select/></div>     仅窄屏显示
 *       <h3 {...dialogSettingsAttrs("heading")}/><p {...dialogSettingsAttrs("subheading")}/>
 *     </div>
 *     <div {...dialogScrollAttrs()}>
 *       分组 <div>:
 *         <div {...dialogSettingsAttrs("row")}>
 *           <div {...dialogSettingsAttrs("row-text")}>
 *             <div {...dialogSettingsAttrs("label")}/><div {...dialogSettingsAttrs("description")}/>
 *           </div>
 *           控件(开关自带的标签视觉隐藏)
 *         </div>
 *     </div>
 *   </div>
 * </DialogContent>
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { inheritContext } from "../primitives/dom";
import * as layer from "../primitives/layer";
import { lastInput, trackModality } from "../primitives/modality";
import * as presence from "../primitives/presence";
import { spring } from "../tokens";
import type { ButtonOptions } from "./button";
import { isMacPlatform } from "./kbd";

export type DialogSize = "sm" | "lg" | "xl";
export type DialogPosition = "center" | "top";

export interface DialogOptions {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  /** 默认 `true`。 */
  modal?: boolean;
}

export interface DialogTriggerOptions {
  asChild?: boolean;
}

export interface DialogContentOptions {
  /** 默认 `sm`。 */
  size?: DialogSize;
  /** 默认 `center`。 */
  position?: DialogPosition;
  /** 默认 `true`。 */
  showCloseButton?: boolean;
  contained?: boolean;
}

export interface DialogCloseOptions {
  asChild?: boolean;
}

export interface DialogIds {
  content: string;
  title: string;
  description: string;
}

export type DialogSettingsPart =
  | "aside"
  | "aside-header"
  | "main"
  | "header"
  | "narrow"
  | "heading"
  | "subheading"
  | "row"
  | "row-text"
  | "label"
  | "description";

/** 加在 `DialogContent` 上:标题和按钮不动,只滚字段。 */
export const DIALOG_SCROLLABLE = "zx-dialog-scrollable";
/** 加在 `DialogContent` 上:左栏右面板的固定高度布局。 */
export const DIALOG_SETTINGS = "zx-dialog-settings";
/** 加在标题或说明上:只给读屏。 */
export const DIALOG_SR_ONLY = "zx-dialog-sr-only";

/** 右上角关闭按钮传给本库 `Button` 的属性。 */
export const dialogCloseButtonOptions = {
  variant: "ghost",
  size: "icon-compact",
  label: "Close",
} as const satisfies ButtonOptions;

export function dialogIds(base: string): DialogIds {
  return { content: `${base}-content`, title: `${base}-title`, description: `${base}-description` };
}

/** 面板的表面级别:所在表面 + 4,最高 8。里面打开的弹层在它之上继续加。 */
export function dialogSurface(substrate = 1): number {
  return Math.min(substrate + 4, 8);
}

export function dialogTriggerAttrs({ asChild, open, ids }: DialogTriggerOptions & { open: boolean; ids: DialogIds }): Attrs {
  const attrs: Attrs = {
    "aria-haspopup": "dialog",
    "aria-expanded": open ? "true" : "false",
    // 关着时面板不在文档里,不写悬空引用。
    "aria-controls": open ? ids.content : undefined,
  };
  return asChild ? attrs : { class: "zx-dialog", "data-part": "trigger", type: "button", ...attrs };
}

export function dialogScrimAttrs({ contained, modal = true }: { contained?: boolean; modal?: boolean } = {}): Attrs {
  return {
    class: "zx-dialog",
    "data-part": "scrim",
    "data-contained": flag(contained),
    "data-modal": flag(modal),
    "aria-hidden": "true",
  };
}

export function dialogContentAttrs({
  size = "sm",
  position = "center",
  contained,
  modal = true,
  ids,
  substrate,
}: DialogContentOptions & { ids: DialogIds; modal?: boolean; substrate?: number }): Attrs {
  return {
    class: "zx-dialog",
    "data-part": "content",
    id: ids.content,
    role: "dialog",
    // 没有可聚焦内容(或触屏打开)时焦点落在面板上。
    tabindex: -1,
    "aria-modal": modal ? "true" : undefined,
    "data-size": size,
    "data-position": position,
    "data-contained": flag(contained),
    "data-surface": String(dialogSurface(substrate)),
  };
}

export function dialogHeaderAttrs(): Attrs {
  return { class: "zx-dialog", "data-part": "header" };
}

export function dialogTitleAttrs({ ids }: { ids: DialogIds }): Attrs {
  return { class: "zx-dialog", "data-part": "title", id: ids.title };
}

export function dialogDescriptionAttrs({ ids }: { ids: DialogIds }): Attrs {
  return { class: "zx-dialog", "data-part": "description", id: ids.description };
}

export function dialogFooterAttrs(): Attrs {
  return { class: "zx-dialog", "data-part": "footer" };
}

export function dialogCloseAttrs({ asChild }: DialogCloseOptions = {}): Attrs {
  return asChild ? {} : { class: "zx-dialog", "data-part": "dismiss", type: "button" };
}

/** 右上角按钮,叠加在 Button 自己的属性上。 */
export function dialogCloseButtonAttrs(): Attrs {
  return { class: "zx-dialog", "data-part": "close" };
}

export function dialogFormAttrs(): Attrs {
  return { class: "zx-dialog", "data-part": "form" };
}

/** 带上下渐隐的滚动区。 */
export function dialogScrollAttrs(): Attrs {
  return { class: "zx-dialog", "data-part": "scroll", "data-zx-scroll-fade": "y" };
}

export function dialogSettingsAttrs(part: DialogSettingsPart): Attrs {
  return { class: "zx-dialog", "data-part": `settings-${part}` };
}

/** 表单提交按钮的 `shortcut`。 */
export function dialogSubmitShortcut(mac = isMacPlatform()): readonly string[] {
  return mac ? ["⌘", "↵"] : ["Ctrl", "↵"];
}

/** 表单里任何字段(含 textarea)按 ⌘/Ctrl + Enter 都提交。单行字段的回车走原生提交。 */
export function dialogFormBehavior(root: HTMLFormElement): Behavior<void> {
  const events = new AbortController();
  root.addEventListener(
    "keydown",
    (event) => {
      if (event.key !== "Enter" || !(event.metaKey || event.ctrlKey)) return;
      if (event.defaultPrevented || event.repeat || event.isComposing) return;
      event.preventDefault();
      root.requestSubmit();
    },
    { signal: events.signal },
  );
  return { update() {}, destroy: () => events.abort() };
}

export interface DialogContentBehaviorOptions {
  open: boolean;
  /** 默认 `true`。 */
  modal?: boolean;
  onOpenChange: (open: boolean) => void;
  /** 退场播完(或兜底超时):框架此时卸载遮罩和面板。 */
  onExitComplete?: () => void;
}

const PANEL = '.zx-dialog[data-part="content"]';
/** 盖在对话框上、但不进层栈的东西:模态打开时不能跟着页面变成 inert。 */
const FLOATING = '.zx-tooltip[data-part="positioner"]';

const opened = new Set<HTMLElement>();
let pressed: Node | null = null;
let pointerType = "";

// 打开对话框的那次按下发生在行为创建之前,所以从模块加载起就记着。
trackModality();
if (typeof document !== "undefined") {
  document.addEventListener(
    "pointerdown",
    (event) => {
      pressed = event.target as Node;
      pointerType = event.pointerType;
    },
    true,
  );
}

/** `root` 是面板;遮罩取它的前一个兄弟节点。 */
export function dialogContentBehavior(
  root: HTMLElement,
  initial: DialogContentBehaviorOptions,
): Behavior<DialogContentBehaviorOptions> {
  let options = initial;
  let open = initial.open;
  let exited = false;
  let fallback: number | undefined;
  let handle: layer.LayerHandle | null = null;
  let opener: HTMLElement | undefined;
  /** 主题、尺寸等照抄它所在处。 */
  let source: Element | null = null;
  let byTouch = false;
  const sibling = root.previousElementSibling;
  const scrim = sibling instanceof HTMLElement && sibling.matches('.zx-dialog[data-part="scrim"]') ? sibling : null;
  const named = new Set<string>();

  function finish(): void {
    if (open || exited) return;
    exited = true;
    clearTimeout(fallback);
    options.onExitComplete?.();
  }

  const panel = presence.behavior(root, { open, kind: "dialog", onExitComplete: finish });
  const backdrop = scrim && presence.behavior(scrim, { open, kind: "fade", tier: "slow" });

  function layerOptions(): layer.LayerOptions {
    return {
      modal: options.modal ?? true,
      onDismiss: () => options.onOpenChange(false),
      inside: () => [
        ...document.querySelectorAll(`[aria-controls="${CSS.escape(root.id)}"], ${FLOATING}`),
      ],
      backdrop: () => scrim,
      // 返回 `undefined` 走默认:`[data-autofocus]`、第一个可聚焦元素、面板。触屏直接给面板,不弹软键盘。
      initialFocus: () => (byTouch ? root : undefined),
      // 返回 `undefined` 时回到打开前聚焦的元素。
      returnFocus: () => opener,
    };
  }

  function inherit(): void {
    // `contained` 不 portal,本来就在子树里。
    if (root.hasAttribute("data-contained") || !source?.isConnected) return;
    inheritContext(root, source);
    if (scrim) inheritContext(scrim, source);
  }

  function attach(): void {
    const triggers = [...document.querySelectorAll<HTMLElement>(`[aria-controls="${CSS.escape(root.id)}"]`)];
    const pointer = lastInput() === "pointer";
    // Safari 点按钮不给焦点,所以指针打开时还要看按在谁身上。
    opener =
      triggers.find((trigger) => trigger.contains(document.activeElement)) ??
      (pointer ? triggers.find((trigger) => trigger.contains(pressed)) : undefined);
    const focused = document.activeElement;
    source = opener ?? triggers[0] ?? (focused === document.body || root.contains(focused) ? null : focused);
    inherit();
    byTouch = pointer && pointerType === "touch";
    const contained = root.hasAttribute("data-contained");
    let nested = false;
    for (const other of opened) {
      // 局部对话框只看包着它的那个,页面上并排的几个预览互不相干。
      nested ||= contained ? other.contains(root) : !other.hasAttribute("data-contained");
    }
    scrim?.toggleAttribute("data-nested", nested);
    opened.add(root);
    handle = layer.behavior(root, layerOptions());
  }

  function detach(): void {
    opened.delete(root);
    handle?.destroy();
    handle = null;
  }

  function name(): void {
    for (const [part, attribute] of [
      ["title", "aria-labelledby"],
      ["description", "aria-describedby"],
    ] as const) {
      let id = "";
      for (const element of root.querySelectorAll(`.zx-dialog[data-part="${part}"]`)) {
        if (element.closest(PANEL) !== root) continue;
        id = element.id;
        break;
      }
      if (id) {
        root.setAttribute(attribute, id);
        named.add(attribute);
      } else if (named.delete(attribute)) {
        root.removeAttribute(attribute);
      }
    }
  }

  const mutations = new MutationObserver(name);
  mutations.observe(root, { childList: true, subtree: true });
  name();
  if (open) attach();

  return {
    update(next) {
      options = next;
      if (next.open === open) {
        handle?.update(layerOptions());
        if (open) inherit();
        return;
      }
      open = next.open;
      clearTimeout(fallback);
      if (open) {
        // 退场途中重开时节点没换,表单要清空。
        for (const form of root.querySelectorAll<HTMLFormElement>('form.zx-dialog[data-part="form"]')) form.reset();
        exited = false;
      } else {
        // 焦点归还与滚动解锁不等退场。
        detach();
      }
      panel.update({ open, kind: "dialog", onExitComplete: finish });
      backdrop?.update({ open, kind: "fade", tier: "slow" });
      if (open) attach();
      // 后台标签页里动画回调可能停摆,到点强制卸载。
      else fallback = window.setTimeout(finish, spring.slow.exit * 1000 + 100);
    },
    destroy() {
      clearTimeout(fallback);
      mutations.disconnect();
      detach();
      panel.destroy();
      backdrop?.destroy();
    },
  };
}
