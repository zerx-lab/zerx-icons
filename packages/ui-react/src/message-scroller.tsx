import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/message-scroller.css";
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
import { createContext, useContext, useImperativeHandle, useState, type HTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior } from "./adapter.ts";
import { Icon } from "./icon.tsx";

const AtEndContext = createContext(true);
const NONE = {};

export interface MessageScrollerHandle {
  scrollToEnd(): void;
}

export interface MessageScrollerProps extends Omit<HTMLAttributes<HTMLDivElement>, "ref"> {
  autoScroll?: boolean;
  peek?: number;
  label?: string;
  onAtEndChange?: (atEnd: boolean) => void;
  ref?: Ref<MessageScrollerHandle>;
}

export function MessageScroller({
  autoScroll,
  peek,
  label,
  onAtEndChange,
  className,
  children,
  ref,
  ...props
}: MessageScrollerProps): ReactNode {
  const [atEnd, setAtEnd] = useState(true);
  const [behaviorRef, handle] = useBehavior(messageScrollerBehavior, {
    autoScroll,
    peek,
    onAtEndChange: (next) => {
      setAtEnd(next);
      onAtEndChange?.(next);
    },
  });
  useImperativeHandle(ref, () => ({ scrollToEnd: () => handle.current?.scrollToEnd() }), [handle]);
  const attrs = reactProps(messageScrollerAttrs());

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={behaviorRef}>
      <div {...reactProps(messageScrollerViewportAttrs({ label }))}>
        <AtEndContext value={atEnd}>{children}</AtEndContext>
        <div data-part="spacer" aria-hidden="true" />
      </div>
    </div>
  );
}

export interface MessageScrollerContentProps extends HTMLAttributes<HTMLDivElement> {
  busy?: boolean;
}

export function MessageScrollerContent({ busy, ...props }: MessageScrollerContentProps): ReactNode {
  const [ref] = useBehavior(messageScrollerContentBehavior, NONE);
  return <div {...props} {...reactProps(messageScrollerContentAttrs({ busy }))} ref={ref} />;
}

export interface MessageScrollerItemProps extends HTMLAttributes<HTMLDivElement> {
  anchor?: boolean;
}

export function MessageScrollerItem({ anchor, ...props }: MessageScrollerItemProps): ReactNode {
  return <div {...props} {...reactProps(messageScrollerItemAttrs({ anchor }))} />;
}

export function MessageScrollerButton({ label }: { label?: string }): ReactNode {
  const atEnd = useContext(AtEndContext);
  const [held, setHeld] = useState(!atEnd);
  if (!atEnd && !held) setHeld(true);
  const [ref] = useBehavior(layout.itemBehavior, {
    ...messageScrollerButtonEnter,
    exiting: atEnd,
    onExitComplete: () => setHeld(false),
  });
  if (atEnd && !held) return null;
  return (
    <button {...reactProps(messageScrollerButtonAttrs({ label }))} ref={ref}>
      <Icon glyph={arrowDown} />
    </button>
  );
}
