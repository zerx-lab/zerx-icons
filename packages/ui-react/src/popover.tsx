/** DatePicker 与 ColorPickerPopover 共用的弹层标记;行为在 core 的 `popover.ts`。 */
import "@zerx-ui/core/styles/popover.css";
import {
  popoverBehavior,
  popoverPanelAttrs,
  popoverPositionerAttrs,
  popoverShieldAttrs,
  type PopoverOptions,
  type PopoverPanelAttrsOptions,
} from "@zerx-ui/core/popover";
import { useContext, useState, type ReactNode, type Ref } from "react";
import { Portal, reactProps, useBehavior } from "./adapter.ts";
import { SurfaceContext } from "./surface.ts";

export interface PopoverProps extends Omit<PopoverOptions, "onExitComplete"> {
  panel: Omit<PopoverPanelAttrsOptions, "substrate">;
  /** 是否铺透明遮挡层。 */
  shield?: boolean;
  panelRef?: Ref<HTMLDivElement>;
  children: ReactNode;
}

/** 打开时挂进 portal,关闭后留到退场播完。 */
export function Popover(props: PopoverProps): ReactNode {
  const [held, setHeld] = useState(props.open);
  if (props.open && !held) setHeld(true);
  return props.open || held ? <PopoverLayer {...props} onExited={() => setHeld(false)} /> : null;
}

function PopoverLayer({
  panel,
  shield,
  panelRef,
  children,
  onExited,
  ...options
}: PopoverProps & { onExited: () => void }): ReactNode {
  const substrate = useContext(SurfaceContext);
  const [ref] = useBehavior(popoverBehavior, { ...options, onExitComplete: onExited });
  return (
    <Portal>
      {shield && <div {...reactProps(popoverShieldAttrs())} />}
      <div {...reactProps(popoverPositionerAttrs())} ref={ref}>
        <div {...reactProps(popoverPanelAttrs({ ...panel, substrate }))} ref={panelRef}>
          <SurfaceContext value={Math.min(substrate + 2, 8)}>{children}</SurfaceContext>
        </div>
      </div>
    </Portal>
  );
}
