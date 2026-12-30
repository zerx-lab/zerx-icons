/** DatePicker 与 ColorPickerPopover 共用的弹层标记;行为在 core 的 `popover.ts`。 */
import {
  popoverBehavior,
  popoverPanelAttrs,
  popoverPositionerAttrs,
  popoverShieldAttrs,
  type PopoverOptions,
  type PopoverPanelAttrsOptions,
} from "@zerx-ui/core/popover";
import { onCleanup, Show, useContext, type JSX } from "solid-js";
import { createBehavior, createHeld, domAttrs, Portal, SurfaceContext } from "./adapter.ts";
import "@zerx-ui/core/styles/popover.css";

export type PopoverProps = Omit<PopoverOptions, "onExitComplete"> & {
  panel: Omit<PopoverPanelAttrsOptions, "substrate">;
  /** 是否铺透明遮挡层。 */
  shield?: boolean;
  /** 面板元素;弹层卸下时传 `null`。 */
  panelRef?: (node: HTMLDivElement | null) => void;
  children: JSX.Element;
};

/** 打开时挂进 portal,关闭后留到退场播完。 */
export function Popover(props: PopoverProps): JSX.Element {
  const { mounted, release } = createHeld(() => props.open);
  return (
    <Show when={mounted()}>
      <PopoverLayer {...props} onExited={release} />
    </Show>
  );
}

function PopoverLayer(props: PopoverProps & { onExited: () => void }): JSX.Element {
  const substrate = useContext(SurfaceContext);
  const behavior = createBehavior(popoverBehavior, () => ({
    open: props.open,
    onOpenChange: props.onOpenChange,
    anchor: props.anchor,
    hole: props.hole,
    inside: props.inside,
    initialFocus: props.initialFocus,
    returnFocus: props.returnFocus,
    onExitComplete: props.onExited,
  }));
  return (
    <Portal>
      <Show when={props.shield}>
        <div {...domAttrs(popoverShieldAttrs())} />
      </Show>
      <div {...domAttrs(popoverPositionerAttrs())} ref={behavior.ref}>
        <div
          {...domAttrs(popoverPanelAttrs({ ...props.panel, substrate: substrate() }))}
          ref={(node) => {
            props.panelRef?.(node);
            onCleanup(() => props.panelRef?.(null));
          }}
        >
          <SurfaceContext.Provider value={() => Math.min(substrate() + 2, 8)}>{props.children}</SurfaceContext.Provider>
        </div>
      </div>
    </Portal>
  );
}
