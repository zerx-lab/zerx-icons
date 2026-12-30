import { cx } from "@zerx-ui/core/attrs";
import {
  createTooltipGroup,
  createTooltipProvider,
  tooltipBubbleAttrs,
  tooltipContentAttrs,
  tooltipContentBehavior,
  tooltipLabelAttrs,
  tooltipPositionerAttrs,
  tooltipPreviousAttrs,
  tooltipShortcutKeys,
  tooltipTextAttrs,
  tooltipTriggerAttrs,
  tooltipTriggerBehavior,
  type TooltipGroupOptions,
  type TooltipOptions,
  type TooltipProviderOptions,
  type TooltipScope,
  type TooltipSide,
} from "@zerx-ui/core/tooltip";
import {
  createContext,
  createEffect,
  createMemo,
  createSignal,
  createUniqueId,
  on,
  Show,
  splitProps,
  useContext,
  type JSX,
} from "solid-js";
import { createBehavior, createChildElement, createHeld, domAttrs, Portal } from "./adapter.ts";
import { KbdGroup } from "./kbd.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/tooltip.css";

export type { TooltipSide };

const TooltipScopeContext = createContext<TooltipScope | null>(null);

export type TooltipProps = TooltipOptions &
  Omit<JSX.HTMLAttributes<HTMLDivElement>, "content" | "children" | "id"> & {
    content: JSX.Element;
    /** 触发气泡的唯一元素。 */
    children: JSX.Element;
  };

/** 不渲染触发器:属性和行为直接挂到子元素上。其余原生属性和 `ref` 给气泡(`role="tooltip"`)。 */
export function Tooltip(props: TooltipProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "content",
    "children",
    "shortcut",
    "side",
    "sideOffset",
    "delayDuration",
    "followCursor",
    "hoverable",
    "open",
    "onOpenChange",
    "class",
  ]);
  const scope = useContext(TooltipScopeContext);
  const id = createUniqueId();
  const [wanted, setWanted] = createSignal(false);
  const shown = () => local.open ?? wanted();
  const { mounted, release } = createHeld(shown);

  const trigger = createBehavior(tooltipTriggerBehavior, () => ({
    open: shown(),
    delayDuration: local.delayDuration,
    hoverable: local.hoverable,
    scope,
    onOpenChange: (next: boolean) => {
      setWanted(next);
      local.onOpenChange?.(next);
    },
  }));
  const child = createChildElement(
    () => local.children,
    trigger.ref,
    () => tooltipTriggerAttrs({ open: shown(), id, shortcut: local.shortcut }),
  );
  // 子元素换了时旧行为随之销毁,它要的状态一起作废。
  createEffect(on(child.element, () => setWanted(false), { defer: true }));

  const bubble = createBehavior(tooltipContentBehavior, () => {
    const node = child.element();
    return {
      open: shown(),
      anchor: () => node,
      side: local.side,
      sideOffset: local.sideOffset,
      followCursor: local.followCursor,
      scope,
      onExitComplete: release,
    };
  });
  const keys = createMemo(() => tooltipShortcutKeys(local.shortcut));

  return (
    <>
      {child.content()}
      <Show when={mounted()}>
        <Portal>
          <div
            {...domAttrs(tooltipPositionerAttrs({ group: scope?.group, hoverable: local.hoverable }))}
            ref={bubble.ref}
          >
            <div {...rest} {...domAttrs(tooltipContentAttrs({ id }))} class={cx("zx-tooltip", local.class)}>
              <div {...domAttrs(tooltipBubbleAttrs())} />
              <div {...domAttrs(tooltipLabelAttrs({ shortcut: local.shortcut }))}>
                <Show when={keys().length > 0} fallback={local.content}>
                  <span {...domAttrs(tooltipTextAttrs())}>{local.content}</span>
                  <KbdGroup keys={keys()} tone="inverted" aria-hidden="true" />
                </Show>
              </div>
              {/* 不渲染子节点,归行为放旧文字。 */}
              <div {...domAttrs(tooltipPreviousAttrs())} />
            </div>
          </div>
        </Portal>
      </Show>
    </>
  );
}

export type TooltipProviderProps = TooltipProviderOptions & {
  children?: JSX.Element;
};

export function TooltipProvider(props: TooltipProviderProps): JSX.Element {
  // 行为用到时才读 `scope.options.*`,直接传 `props` 就一直是最新值。
  return (
    <TooltipScopeContext.Provider value={createTooltipProvider(props)}>{props.children}</TooltipScopeContext.Provider>
  );
}

export type TooltipGroupProps = TooltipGroupOptions & {
  children?: JSX.Element;
};

export function TooltipGroup(props: TooltipGroupProps): JSX.Element {
  const scope = createTooltipGroup(props);
  return <TooltipScopeContext.Provider value={scope}>{props.children}</TooltipScopeContext.Provider>;
}
