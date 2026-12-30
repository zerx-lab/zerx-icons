import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/dialog.css";
import { cx, type Attrs } from "@zerx-ui/core/attrs";
import {
  dialogCloseAttrs,
  dialogCloseButtonAttrs,
  dialogCloseButtonOptions,
  dialogContentAttrs,
  dialogContentBehavior,
  dialogDescriptionAttrs,
  dialogFooterAttrs,
  dialogHeaderAttrs,
  dialogIds,
  dialogScrimAttrs,
  dialogSurface,
  dialogTitleAttrs,
  dialogTriggerAttrs,
  type DialogCloseOptions,
  type DialogContentOptions,
  type DialogIds,
  type DialogOptions,
  type DialogTriggerOptions,
} from "@zerx-ui/core/dialog";
import { close } from "@zerx-ui/core/glyphs";
import {
  createContext,
  useContext,
  useId,
  useMemo,
  useState,
  type ComponentPropsWithRef,
  type MouseEvent,
  type ReactNode,
} from "react";
import { Portal, Slot, reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Button } from "./button.tsx";
import { Icon } from "./icon.tsx";
import { SurfaceContext } from "./surface.ts";

export type { DialogPosition, DialogSize } from "@zerx-ui/core/dialog";

interface DialogContextValue {
  open: boolean;
  modal: boolean;
  ids: DialogIds;
  setOpen: (open: boolean) => void;
}

const DialogContext = createContext<DialogContextValue | null>(null);

function useDialog(): DialogContextValue {
  const context = useContext(DialogContext);
  if (!context) throw new Error("Dialog 的部件要放在 <Dialog> 里");
  return context;
}

export type DialogProps = DialogOptions & { children?: ReactNode };

export function Dialog({ open, defaultOpen = false, onOpenChange, modal = true, children }: DialogProps): ReactNode {
  const [current, setOpen] = useControllable(open, defaultOpen, onOpenChange);
  const base = useId();
  const context = useMemo(
    () => ({ open: current, modal, ids: dialogIds(base), setOpen }),
    [current, modal, base, setOpen],
  );
  return <DialogContext value={context}>{children}</DialogContext>;
}

export type DialogTriggerProps = ComponentPropsWithRef<"button"> & DialogTriggerOptions;

export type DialogCloseProps = ComponentPropsWithRef<"button"> & DialogCloseOptions;

/** 触发与关闭只差要写的属性和点击后的状态。 */
function DialogButton({
  asChild,
  attrs,
  next,
  className,
  onClick,
  ...props
}: DialogTriggerProps & { attrs: Attrs; next: boolean }): ReactNode {
  const { setOpen } = useDialog();
  const own = reactProps(attrs);
  function handleClick(event: MouseEvent<HTMLButtonElement>): void {
    onClick?.(event);
    if (!event.defaultPrevented) setOpen(next);
  }
  const merged = { ...props, ...own, className: cx(own.className, className) || undefined, onClick: handleClick };
  return asChild ? <Slot {...merged} /> : <button {...merged} />;
}

export function DialogTrigger({ asChild = false, ...props }: DialogTriggerProps): ReactNode {
  const { open, ids } = useDialog();
  return <DialogButton {...props} asChild={asChild} attrs={dialogTriggerAttrs({ asChild, open, ids })} next />;
}

export function DialogClose({ asChild = false, ...props }: DialogCloseProps): ReactNode {
  return <DialogButton {...props} asChild={asChild} attrs={dialogCloseAttrs({ asChild })} next={false} />;
}

export type DialogContentProps = ComponentPropsWithRef<"div"> & DialogContentOptions;

export function DialogContent({
  size,
  position,
  showCloseButton = true,
  contained,
  className,
  children,
  ref,
  ...props
}: DialogContentProps): ReactNode {
  const { open, modal, ids, setOpen } = useDialog();
  const substrate = useContext(SurfaceContext);
  const [held, setHeld] = useState(open);
  if (open && !held) setHeld(true);
  const [behaviorRef] = useBehavior(dialogContentBehavior, {
    open,
    modal,
    onOpenChange: setOpen,
    onExitComplete: () => setHeld(false),
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  if (!open && !held) return null;

  const attrs = reactProps(dialogContentAttrs({ size, position, contained, modal, ids, substrate }));
  // 遮罩必须紧挨在面板前面。
  const panel = (
    <>
      <div {...reactProps(dialogScrimAttrs({ contained, modal }))} />
      <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
        <SurfaceContext value={dialogSurface(substrate)}>{children}</SurfaceContext>
        {showCloseButton && (
          <Button {...dialogCloseButtonOptions} {...reactProps(dialogCloseButtonAttrs())} onClick={() => setOpen(false)}>
            <Icon glyph={close} />
          </Button>
        )}
      </div>
    </>
  );
  return contained ? panel : <Portal>{panel}</Portal>;
}

export type DialogHeaderProps = ComponentPropsWithRef<"div">;

export function DialogHeader({ className, ...props }: DialogHeaderProps): ReactNode {
  const attrs = reactProps(dialogHeaderAttrs());
  return <div {...props} {...attrs} className={cx(attrs.className, className)} />;
}

export type DialogTitleProps = ComponentPropsWithRef<"h2">;

export function DialogTitle({ className, ...props }: DialogTitleProps): ReactNode {
  const attrs = reactProps(dialogTitleAttrs(useDialog()));
  return <h2 {...props} {...attrs} className={cx(attrs.className, className)} />;
}

export type DialogDescriptionProps = ComponentPropsWithRef<"p">;

export function DialogDescription({ className, ...props }: DialogDescriptionProps): ReactNode {
  const attrs = reactProps(dialogDescriptionAttrs(useDialog()));
  return <p {...props} {...attrs} className={cx(attrs.className, className)} />;
}

export type DialogFooterProps = ComponentPropsWithRef<"div">;

export function DialogFooter({ className, ...props }: DialogFooterProps): ReactNode {
  const attrs = reactProps(dialogFooterAttrs());
  return <div {...props} {...attrs} className={cx(attrs.className, className)} />;
}
