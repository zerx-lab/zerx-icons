import { cx } from "@zerx-ui/core/attrs";
import { arrowDown } from "@zerx-ui/core/glyphs";
import {
  messageScrollerAttrs,
  messageScrollerBehavior,
  messageScrollerButtonAttrs,
  messageScrollerButtonEnter,
  messageScrollerContentAttrs,
  messageScrollerContentBehavior,
  messageScrollerItemAttrs,
  messageScrollerViewportAttrs,
} from "@zerx-ui/core/message-scroller";
import * as layout from "@zerx-ui/core/primitives/layout";
import { createContext, createSignal, Show, splitProps, useContext, type Accessor, type JSX } from "solid-js";
import { createBehavior, createHeld, domAttrs, mergeRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/message-scroller.css";

const AtEndContext = createContext<Accessor<boolean>>(() => true);
const NONE = () => ({});

export interface MessageScrollerHandle {
  scrollToEnd(): void;
}

export type MessageScrollerProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "ref"> & {
  autoScroll?: boolean;
  peek?: number;
  label?: string;
  onAtEndChange?: (atEnd: boolean) => void;
  /** 拿到的是实例方法,不是节点。 */
  ref?: MessageScrollerHandle | ((handle: MessageScrollerHandle) => void);
};

export function MessageScroller(props: MessageScrollerProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "autoScroll",
    "peek",
    "label",
    "onAtEndChange",
    "class",
    "children",
    "ref",
  ]);
  const [atEnd, setAtEnd] = createSignal(true);
  const behavior = createBehavior(messageScrollerBehavior, () => ({
    autoScroll: local.autoScroll,
    peek: local.peek,
    onAtEndChange: (next: boolean) => {
      setAtEnd(next);
      local.onAtEndChange?.(next);
    },
  }));
  if (typeof local.ref === "function") local.ref({ scrollToEnd: () => behavior.handle()?.scrollToEnd() });

  return (
    <div
      {...rest}
      {...domAttrs(messageScrollerAttrs())}
      class={cx("zx-message-scroller", local.class)}
      ref={behavior.ref}
    >
      <div {...domAttrs(messageScrollerViewportAttrs({ label: local.label }))}>
        <AtEndContext.Provider value={atEnd}>{local.children}</AtEndContext.Provider>
        <div data-part="spacer" aria-hidden="true" />
      </div>
    </div>
  );
}

export type MessageScrollerContentProps = JSX.HTMLAttributes<HTMLDivElement> & {
  busy?: boolean;
};

export function MessageScrollerContent(props: MessageScrollerContentProps): JSX.Element {
  const [local, rest] = splitProps(props, ["busy", "ref"]);
  const behavior = createBehavior(messageScrollerContentBehavior, NONE);
  return (
    <div
      {...rest}
      {...domAttrs(messageScrollerContentAttrs({ busy: local.busy }))}
      ref={mergeRefs(behavior.ref, local.ref)}
    />
  );
}

export type MessageScrollerItemProps = JSX.HTMLAttributes<HTMLDivElement> & {
  anchor?: boolean;
};

export function MessageScrollerItem(props: MessageScrollerItemProps): JSX.Element {
  const [local, rest] = splitProps(props, ["anchor"]);
  return <div {...rest} {...domAttrs(messageScrollerItemAttrs({ anchor: local.anchor }))} />;
}

export function MessageScrollerButton(props: { label?: string }): JSX.Element {
  const atEnd = useContext(AtEndContext);
  const { mounted, release } = createHeld(() => !atEnd());
  const behavior = createBehavior(layout.itemBehavior, () => ({
    ...messageScrollerButtonEnter,
    exiting: atEnd(),
    onExitComplete: release,
  }));
  return (
    <Show when={mounted()}>
      <button {...domAttrs(messageScrollerButtonAttrs({ label: props.label }))} ref={behavior.ref}>
        <Icon glyph={arrowDown} />
      </button>
    </Show>
  );
}
