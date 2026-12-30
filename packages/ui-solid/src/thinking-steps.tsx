import { cx } from "@zerx-ui/core/attrs";
import { chevronRight } from "@zerx-ui/core/glyphs";
import { itemBehavior } from "@zerx-ui/core/primitives/layout";
import {
  thinkingStepAttrs,
  thinkingStepBehavior,
  thinkingStepBodyAttrs,
  thinkingStepImageEnter,
  thinkingStepSourceEnter,
  thinkingStepsAttrs,
  thinkingStepsHeaderAttrs,
  thinkingStepsHref,
  thinkingStepsOpen,
  thinkingStepsPanelAttrs,
  thinkingStepsPanelBehavior,
  type ThinkingStepStatus,
  type ThinkingStepsOptions,
  type ThinkingStepsSize,
} from "@zerx-ui/core/thinking-steps";
import {
  children,
  createContext,
  createSignal,
  createUniqueId,
  Index,
  mergeProps,
  Show,
  splitProps,
  untrack,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { callHandler, createBehavior, domAttrs } from "./adapter.ts";
import { Badge, type BadgeProps } from "./badge.tsx";
import { Icon } from "./icon.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/thinking-steps.css";

export type { ThinkingStepStatus, ThinkingStepsSize };

interface ThinkingStepsContextValue {
  open: Accessor<boolean>;
  running: Accessor<boolean>;
  panelId: string;
  toggle: () => void;
}

const ThinkingStepsContext = createContext<ThinkingStepsContextValue>();

function useThinkingSteps(): ThinkingStepsContextValue {
  const context = useContext(ThinkingStepsContext);
  if (!context) throw new Error("ThinkingSteps 的部件要放在 <ThinkingSteps> 里");
  return context;
}

export type ThinkingStepsProps = JSX.HTMLAttributes<HTMLDivElement> & ThinkingStepsOptions;

export function ThinkingSteps(props: ThinkingStepsProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "open",
    "defaultOpen",
    "onOpenChange",
    "running",
    "size",
    "class",
    "children",
  ]);
  const [manual, setManual] = createSignal<boolean>();
  const shown = () =>
    thinkingStepsOpen({ open: local.open, manual: manual(), running: local.running, defaultOpen: local.defaultOpen });
  const context: ThinkingStepsContextValue = {
    open: shown,
    running: () => local.running === true,
    panelId: createUniqueId(),
    toggle: () => {
      const next = !shown();
      setManual(next);
      local.onOpenChange?.(next);
    },
  };
  return (
    <ThinkingStepsContext.Provider value={context}>
      <div
        {...rest}
        {...domAttrs(thinkingStepsAttrs({ size: local.size }))}
        class={cx("zx-thinking-steps", local.class)}
      >
        {local.children}
      </div>
    </ThinkingStepsContext.Provider>
  );
}

type DisclosureProps = JSX.ButtonHTMLAttributes<HTMLButtonElement> & {
  open: boolean;
  panelId: string;
  shimmer?: boolean;
  meta?: JSX.Element;
};

function Disclosure(props: DisclosureProps): JSX.Element {
  const [local, rest] = splitProps(props, ["open", "panelId", "shimmer", "meta", "children"]);
  const meta = children(() => local.meta);
  return (
    <button {...rest} {...domAttrs(thinkingStepsHeaderAttrs({ open: local.open, panelId: local.panelId }))}>
      <span data-part="label">
        <span data-part="sizer" aria-hidden="true">
          {local.children}
        </span>
        <span data-part="title" data-zx-shimmer={local.shimmer ? "" : undefined}>
          {local.children}
        </span>
      </span>
      {/* `0` 和空串也要有外层元素。 */}
      <Show when={meta() != null && meta() !== false}>
        <span data-part="meta">{meta()}</span>
      </Show>
      <Icon glyph={chevronRight} data-part="chevron" />
    </button>
  );
}

function Panel(props: { open: boolean; id: string; children?: JSX.Element }): JSX.Element {
  const behavior = createBehavior(thinkingStepsPanelBehavior, () => ({ open: props.open }));
  return (
    <div {...domAttrs(thinkingStepsPanelAttrs({ id: props.id }))} ref={behavior.ref}>
      <div data-part="collapse-content">
        <div data-part="content">{props.children}</div>
      </div>
    </div>
  );
}

export type ThinkingStepsHeaderProps = JSX.ButtonHTMLAttributes<HTMLButtonElement> & {
  meta?: JSX.Element;
};

export function ThinkingStepsHeader(props: ThinkingStepsHeaderProps): JSX.Element {
  const [local, rest] = splitProps(mergeProps({ children: "Thinking" as JSX.Element }, props), [
    "children",
    "meta",
    "onClick",
  ]);
  const context = useThinkingSteps();
  return (
    <Disclosure
      {...rest}
      open={context.open()}
      panelId={context.panelId}
      shimmer={context.running()}
      meta={local.meta}
      onClick={(event) => {
        callHandler(local.onClick, event);
        if (!event.defaultPrevented) context.toggle();
      }}
    >
      {local.children}
    </Disclosure>
  );
}

export function ThinkingStepsContent(props: { children?: JSX.Element }): JSX.Element {
  const context = useThinkingSteps();
  return (
    <Panel open={context.open()} id={context.panelId}>
      {props.children}
    </Panel>
  );
}

export interface ThinkingStepProps {
  label: string;
  icon?: JSX.Element;
  showIcon?: boolean;
  description?: string;
  meta?: JSX.Element;
  href?: string;
  status?: ThinkingStepStatus;
  /** 内容淡入前的延迟(秒),默认 0.08。 */
  delay?: number;
  isLast?: boolean;
  children?: JSX.Element;
}

function Step(props: ThinkingStepProps): JSX.Element {
  const behavior = createBehavior(thinkingStepBehavior, () => ({ delay: props.delay }));
  const icon = children(() => props.icon);
  const meta = children(() => props.meta);
  const status = () => props.status ?? "complete";
  const link = () => thinkingStepsHref(props.href);
  return (
    <div {...domAttrs(thinkingStepAttrs())} ref={behavior.ref}>
      <div data-part="collapse-content">
        <div {...domAttrs(thinkingStepBodyAttrs({ status: status() }))}>
          <span data-part="rail" aria-hidden="true">
            <Show when={(props.showIcon ?? true) && icon()} fallback={<span data-part="dot" />}>
              <span data-part="icon">{icon()}</span>
            </Show>
            <Show when={!props.isLast}>
              <span data-part="connector" />
            </Show>
          </span>
          <div data-part="column">
            <div data-part="line">
              <span data-part="step-label" data-zx-shimmer={status() === "active" ? "" : undefined}>
                <Show when={link()} fallback={props.label}>
                  <a data-part="link" href={link()} target="_blank" rel="noreferrer">
                    {props.label}
                    <span data-part="sr"> (opens in a new tab)</span>
                  </a>
                </Show>
                {status() === "active" && "…"}
              </span>
              <Show when={meta() != null && meta() !== false}>
                <span data-part="meta">{meta()}</span>
              </Show>
            </div>
            <Show when={props.description}>
              <div data-part="description">{props.description}</div>
            </Show>
            {props.children}
          </div>
        </div>
      </div>
    </div>
  );
}

export function ThinkingStep(props: ThinkingStepProps): JSX.Element {
  return (
    <Show when={props.status !== "pending"}>
      <Step {...props} />
    </Show>
  );
}

export interface ThinkingStepDetailsProps {
  summary: string;
  details?: readonly string[];
  defaultOpen?: boolean;
  children?: JSX.Element;
}

export function ThinkingStepDetails(props: ThinkingStepDetailsProps): JSX.Element {
  const [open, setOpen] = createSignal(untrack(() => props.defaultOpen ?? false));
  const id = createUniqueId();
  return (
    <div data-part="details">
      <Disclosure open={open()} panelId={id} onClick={() => setOpen(!open())}>
        {props.summary}
      </Disclosure>
      <Panel open={open()} id={id}>
        <Index each={props.details}>{(line) => <div data-part="detail">{line()}</div>}</Index>
        {props.children}
      </Panel>
    </div>
  );
}

export function ThinkingStepSources(props: { children?: JSX.Element }): JSX.Element {
  return <div data-part="sources">{props.children}</div>;
}

export interface ThinkingStepSourceProps {
  children?: JSX.Element;
  color?: BadgeProps["color"];
  delay?: number;
}

export function ThinkingStepSource(props: ThinkingStepSourceProps): JSX.Element {
  const behavior = createBehavior(itemBehavior, () => thinkingStepSourceEnter(props.delay ?? 0));
  return (
    <span data-part="source" ref={behavior.ref}>
      <Badge size="compact" color={props.color ?? "gray"}>
        {props.children}
      </Badge>
    </span>
  );
}

export interface ThinkingStepImageProps {
  src: string;
  alt?: string;
  caption?: string;
  delay?: number;
}

export function ThinkingStepImage(props: ThinkingStepImageProps): JSX.Element {
  const behavior = createBehavior(itemBehavior, () => thinkingStepImageEnter(props.delay ?? 0));
  return (
    <figure data-part="figure" ref={behavior.ref}>
      <span data-part="frame">
        <img src={props.src} alt={props.alt ?? ""} />
      </span>
      <Show when={props.caption}>
        <figcaption data-part="caption">{props.caption}</figcaption>
      </Show>
    </figure>
  );
}
