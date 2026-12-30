import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/tooltip.css";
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
  type TooltipScope,
} from "@zerx-ui/core/tooltip";
import {
  createContext,
  useContext,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type HTMLAttributes,
  type ReactElement,
  type ReactNode,
  type Ref,
} from "react";
import { Portal, Slot, reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { KbdGroup, useShortcutMac } from "./kbd.tsx";

export type { TooltipSide } from "@zerx-ui/core/tooltip";

const TooltipContext = createContext<TooltipScope | null>(null);

export type TooltipProviderProps = TooltipGroupOptions & { children?: ReactNode };

export type TooltipGroupProps = TooltipProviderProps;

function useScope(
  create: (options: TooltipGroupOptions) => TooltipScope,
  { delayDuration, skipDelayDuration }: TooltipGroupOptions,
): TooltipScope {
  const [scope] = useState(() => create({ delayDuration, skipDelayDuration }));
  useLayoutEffect(() => {
    scope.options = { delayDuration, skipDelayDuration };
  });
  return scope;
}

export function TooltipProvider({ children, ...options }: TooltipProviderProps): ReactNode {
  return <TooltipContext value={useScope(createTooltipProvider, options)}>{children}</TooltipContext>;
}

export function TooltipGroup({ children, ...options }: TooltipGroupProps): ReactNode {
  return <TooltipContext value={useScope(createTooltipGroup, options)}>{children}</TooltipContext>;
}

/** 多出来的原生属性和 `ref` 落到触发元素上。 */
export interface TooltipProps extends Omit<HTMLAttributes<HTMLElement>, "content" | "children">, TooltipOptions {
  content: ReactNode;
  /** 触发 tooltip 的唯一元素,要能接收 `ref` 和原生属性。 */
  children: ReactElement;
  ref?: Ref<HTMLElement>;
}

export function Tooltip({
  content,
  children,
  shortcut,
  side,
  sideOffset,
  delayDuration,
  followCursor,
  hoverable,
  open,
  onOpenChange,
  ref,
  ...props
}: TooltipProps): ReactNode {
  const [wanted, setWanted] = useState(false);
  const shown = open ?? wanted;
  const [held, setHeld] = useState(shown);
  if (shown && !held) setHeld(true);
  const id = useId();
  const scope = useContext(TooltipContext);
  const mac = useShortcutMac();
  // 换算好的键帽以数组传给 core,服务端与水合才按同一个平台。
  const keys = tooltipShortcutKeys(shortcut, mac);

  const anchor = useRef<HTMLElement>(null);
  const [triggerRef] = useBehavior(tooltipTriggerBehavior, {
    open: shown,
    onOpenChange: (next) => {
      setWanted(next);
      onOpenChange?.(next);
    },
    delayDuration,
    hoverable,
    scope,
  });
  const [positionerRef] = useBehavior(tooltipContentBehavior, {
    open: shown,
    anchor: () => anchor.current,
    side,
    sideOffset,
    followCursor,
    scope,
    onExitComplete: () => setHeld(false),
  });
  const rootRef = useMergedRefs<HTMLElement>(anchor, triggerRef, ref);

  return (
    <>
      <Slot {...props} {...reactProps(tooltipTriggerAttrs({ open: shown, id, shortcut: keys }))} ref={rootRef}>
        {children}
      </Slot>
      {(shown || held) && (
        <Portal>
          <div
            {...reactProps(tooltipPositionerAttrs({ group: scope?.group === true, hoverable }))}
            ref={positionerRef}
          >
            <div {...reactProps(tooltipContentAttrs({ id }))}>
              <div {...reactProps(tooltipBubbleAttrs())} />
              <div {...reactProps(tooltipLabelAttrs({ shortcut: keys }))}>
                {keys.length > 0 ? (
                  <>
                    <span {...reactProps(tooltipTextAttrs())}>{content}</span>
                    <KbdGroup keys={keys} tone="inverted" aria-hidden="true" />
                  </>
                ) : (
                  content
                )}
              </div>
              <div {...reactProps(tooltipPreviousAttrs())} />
            </div>
          </div>
        </Portal>
      )}
    </>
  );
}
