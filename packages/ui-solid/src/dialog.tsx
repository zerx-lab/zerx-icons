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
  type DialogContentOptions,
  type DialogIds,
  type DialogOptions,
  type DialogPosition,
  type DialogSize,
} from "@zerx-ui/core/dialog";
import { close } from "@zerx-ui/core/glyphs";
import {
  createContext,
  createUniqueId,
  mergeProps,
  Show,
  splitProps,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import {
  callHandler,
  createBehavior,
  createControllable,
  createHeld,
  domAttrs,
  mergeRefs,
  Portal,
  slot,
  SurfaceContext,
  type SlotProps,
} from "./adapter.ts";
import { Button } from "./button.tsx";
import { Icon } from "./icon.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/dialog.css";

export type { DialogPosition, DialogSize };

interface DialogContextValue {
  open: Accessor<boolean>;
  setOpen: (open: boolean) => void;
  modal: Accessor<boolean>;
  ids: DialogIds;
}

const DialogContext = createContext<DialogContextValue>();

function useDialog(): DialogContextValue {
  const dialog = useContext(DialogContext);
  if (!dialog) throw new Error("Dialog 的部件要放在 <Dialog> 里");
  return dialog;
}

export type DialogProps = DialogOptions & {
  children?: JSX.Element;
};

export function Dialog(props: DialogProps): JSX.Element {
  const [open, setOpen] = createControllable(
    () => props.open,
    props.defaultOpen ?? false,
    (next) => props.onOpenChange?.(next),
  );
  const context: DialogContextValue = {
    open,
    setOpen,
    modal: () => props.modal ?? true,
    ids: dialogIds(createUniqueId()),
  };
  return <DialogContext.Provider value={context}>{props.children}</DialogContext.Provider>;
}

export type DialogCloseProps = JSX.ButtonHTMLAttributes<HTMLElement> & {
  /** 不另外渲染按钮,把属性交给这个函数返回的元素:`asChild={(props) => <Button {...props}>…</Button>}`。 */
  asChild?: (props: SlotProps) => JSX.Element;
};

export type DialogTriggerProps = DialogCloseProps;

/** 触发器与关闭按钮只差属性和点击后要做的事。 */
function control(props: DialogCloseProps, attrs: Accessor<Attrs>, activate: () => void): JSX.Element {
  const [local, rest] = splitProps(props, ["asChild", "class", "onClick"]);
  const onClick: JSX.EventHandler<HTMLElement, MouseEvent> = (event) => {
    callHandler(local.onClick, event);
    if (!event.defaultPrevented) activate();
  };
  const merged = mergeProps(rest, () => domAttrs(attrs()), {
    get class() {
      return cx(attrs().class, local.class) || undefined;
    },
    onClick,
  });
  return slot("button", local.asChild, merged as SlotProps);
}

export function DialogTrigger(props: DialogTriggerProps): JSX.Element {
  const dialog = useDialog();
  return control(
    props,
    () => dialogTriggerAttrs({ asChild: Boolean(props.asChild), open: dialog.open(), ids: dialog.ids }),
    () => dialog.setOpen(true),
  );
}

export function DialogClose(props: DialogCloseProps): JSX.Element {
  const dialog = useDialog();
  return control(
    props,
    () => dialogCloseAttrs({ asChild: Boolean(props.asChild) }),
    () => dialog.setOpen(false),
  );
}

export type DialogContentProps = JSX.HTMLAttributes<HTMLDivElement> & DialogContentOptions;

export function DialogContent(props: DialogContentProps): JSX.Element {
  const dialog = useDialog();
  const { mounted, release } = createHeld(dialog.open);
  return (
    <Show when={mounted()}>
      <Show
        when={props.contained}
        fallback={
          <Portal>
            <DialogPanel {...props} onExitComplete={release} />
          </Portal>
        }
      >
        <DialogPanel {...props} onExitComplete={release} />
      </Show>
    </Show>
  );
}

/** 遮罩和面板:只在挂载期间存在,行为随它一起建和销毁。 */
function DialogPanel(props: DialogContentProps & { onExitComplete: () => void }): JSX.Element {
  const dialog = useDialog();
  const substrate = useContext(SurfaceContext);
  const [local, rest] = splitProps(props, [
    "size",
    "position",
    "showCloseButton",
    "contained",
    "class",
    "children",
    "ref",
    "onExitComplete",
  ]);
  const behavior = createBehavior(dialogContentBehavior, () => ({
    open: dialog.open(),
    modal: dialog.modal(),
    onOpenChange: dialog.setOpen,
    onExitComplete: local.onExitComplete,
  }));
  return (
    <>
      <div {...domAttrs(dialogScrimAttrs({ contained: local.contained, modal: dialog.modal() }))} />
      <div
        {...rest}
        {...domAttrs(
          dialogContentAttrs({
            size: local.size,
            position: local.position,
            contained: local.contained,
            modal: dialog.modal(),
            ids: dialog.ids,
            substrate: substrate(),
          }),
        )}
        class={cx("zx-dialog", local.class)}
        ref={mergeRefs(behavior.ref, local.ref)}
      >
        <SurfaceContext.Provider value={() => dialogSurface(substrate())}>
          {local.children}
          <Show when={local.showCloseButton ?? true}>
            <Button
              {...dialogCloseButtonOptions}
              {...domAttrs(dialogCloseButtonAttrs())}
              onClick={() => dialog.setOpen(false)}
            >
              <Icon glyph={close} />
            </Button>
          </Show>
        </SurfaceContext.Provider>
      </div>
    </>
  );
}

export type DialogHeaderProps = JSX.HTMLAttributes<HTMLDivElement>;

export function DialogHeader(props: DialogHeaderProps): JSX.Element {
  const [local, rest] = splitProps(props, ["class"]);
  return <div {...rest} {...domAttrs(dialogHeaderAttrs())} class={cx("zx-dialog", local.class)} />;
}

export type DialogTitleProps = JSX.HTMLAttributes<HTMLHeadingElement>;

export function DialogTitle(props: DialogTitleProps): JSX.Element {
  const { ids } = useDialog();
  const [local, rest] = splitProps(props, ["class"]);
  return <h2 {...rest} {...domAttrs(dialogTitleAttrs({ ids }))} class={cx("zx-dialog", local.class)} />;
}

export type DialogDescriptionProps = JSX.HTMLAttributes<HTMLParagraphElement>;

export function DialogDescription(props: DialogDescriptionProps): JSX.Element {
  const { ids } = useDialog();
  const [local, rest] = splitProps(props, ["class"]);
  return <p {...rest} {...domAttrs(dialogDescriptionAttrs({ ids }))} class={cx("zx-dialog", local.class)} />;
}

export type DialogFooterProps = JSX.HTMLAttributes<HTMLDivElement>;

export function DialogFooter(props: DialogFooterProps): JSX.Element {
  const [local, rest] = splitProps(props, ["class"]);
  return <div {...rest} {...domAttrs(dialogFooterAttrs())} class={cx("zx-dialog", local.class)} />;
}
