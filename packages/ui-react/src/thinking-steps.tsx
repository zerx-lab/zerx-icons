import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/thinking-steps.css";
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
} from "@zerx-ui/core/thinking-steps";
import {
  createContext,
  useContext,
  useId,
  useMemo,
  useState,
  type ButtonHTMLAttributes,
  type HTMLAttributes,
  type ReactNode,
} from "react";
import { reactProps, useBehavior, useControllable } from "./adapter.ts";
import { Badge, type BadgeProps } from "./badge.tsx";
import { Icon } from "./icon.tsx";

export type { ThinkingStepStatus, ThinkingStepsSize } from "@zerx-ui/core/thinking-steps";

interface ThinkingStepsContextValue {
  open: boolean;
  running: boolean;
  panelId: string;
  toggle: () => void;
}

const ThinkingStepsContext = createContext<ThinkingStepsContextValue | null>(null);

function useThinkingSteps(): ThinkingStepsContextValue {
  const context = useContext(ThinkingStepsContext);
  if (!context) throw new Error("ThinkingSteps 的部件要放在 <ThinkingSteps> 里");
  return context;
}

export interface ThinkingStepsProps extends HTMLAttributes<HTMLDivElement>, ThinkingStepsOptions {}

export function ThinkingSteps({
  open,
  defaultOpen,
  onOpenChange,
  running,
  size,
  className,
  children,
  ...props
}: ThinkingStepsProps): ReactNode {
  const [manual, setManual] = useState<boolean>();
  const shown = thinkingStepsOpen({ open, manual, running, defaultOpen });
  const panelId = useId();
  const attrs = reactProps(thinkingStepsAttrs({ size }));
  const context = {
    open: shown,
    running: running === true,
    panelId,
    toggle: () => {
      setManual(!shown);
      onOpenChange?.(!shown);
    },
  };
  return (
    <ThinkingStepsContext value={context}>
      <div {...props} {...attrs} className={cx(attrs.className, className)}>
        {children}
      </div>
    </ThinkingStepsContext>
  );
}

interface DisclosureProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  open: boolean;
  panelId: string;
  shimmer?: boolean;
  meta?: ReactNode;
}

function Disclosure({ open, panelId, shimmer, meta, children, ...props }: DisclosureProps): ReactNode {
  return (
    <button {...props} {...reactProps(thinkingStepsHeaderAttrs({ open, panelId }))}>
      <span data-part="label">
        <span data-part="sizer" aria-hidden="true">
          {children}
        </span>
        <span data-part="title" data-zx-shimmer={shimmer ? "" : undefined}>
          {children}
        </span>
      </span>
      {meta !== undefined && meta !== null && meta !== false && <span data-part="meta">{meta}</span>}
      <Icon glyph={chevronRight} data-part="chevron" />
    </button>
  );
}

function Panel({ open, id, children }: { open: boolean; id: string; children: ReactNode }): ReactNode {
  const [ref] = useBehavior(thinkingStepsPanelBehavior, { open });
  return (
    <div {...reactProps(thinkingStepsPanelAttrs({ id }))} ref={ref}>
      <div data-part="collapse-content">
        <div data-part="content">{children}</div>
      </div>
    </div>
  );
}

export interface ThinkingStepsHeaderProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  meta?: ReactNode;
}

export function ThinkingStepsHeader({ children = "Thinking", meta, onClick, ...props }: ThinkingStepsHeaderProps): ReactNode {
  const { open, running, panelId, toggle } = useThinkingSteps();
  return (
    <Disclosure
      {...props}
      open={open}
      panelId={panelId}
      shimmer={running}
      meta={meta}
      onClick={(event) => {
        onClick?.(event);
        if (!event.defaultPrevented) toggle();
      }}
    >
      {children}
    </Disclosure>
  );
}

export function ThinkingStepsContent({ children }: { children?: ReactNode }): ReactNode {
  const { open, panelId } = useThinkingSteps();
  return (
    <Panel open={open} id={panelId}>
      {children}
    </Panel>
  );
}

export interface ThinkingStepProps {
  label: string;
  icon?: ReactNode;
  showIcon?: boolean;
  description?: string;
  meta?: ReactNode;
  href?: string;
  status?: ThinkingStepStatus;
  /** 内容淡入前的延迟(秒),默认 0.08。 */
  delay?: number;
  isLast?: boolean;
  children?: ReactNode;
}

function Step({
  label,
  icon,
  showIcon = true,
  description,
  meta,
  href,
  status = "complete",
  delay,
  isLast,
  children,
}: ThinkingStepProps): ReactNode {
  const [ref] = useBehavior(thinkingStepBehavior, { delay });
  const link = thinkingStepsHref(href);
  return (
    <div {...reactProps(thinkingStepAttrs())} ref={ref}>
      <div data-part="collapse-content">
        <div {...reactProps(thinkingStepBodyAttrs({ status }))}>
          <span data-part="rail" aria-hidden="true">
            {showIcon && icon ? <span data-part="icon">{icon}</span> : <span data-part="dot" />}
            {!isLast && <span data-part="connector" />}
          </span>
          <div data-part="column">
            <div data-part="line">
              <span data-part="step-label" data-zx-shimmer={status === "active" ? "" : undefined}>
                {link ? (
                  <a data-part="link" href={link} target="_blank" rel="noreferrer">
                    {label}
                    <span data-part="sr"> (opens in a new tab)</span>
                  </a>
                ) : (
                  label
                )}
                {status === "active" && "…"}
              </span>
              {meta !== undefined && meta !== null && meta !== false && <span data-part="meta">{meta}</span>}
            </div>
            {description && <div data-part="description">{description}</div>}
            {children}
          </div>
        </div>
      </div>
    </div>
  );
}

export function ThinkingStep(props: ThinkingStepProps): ReactNode {
  return props.status === "pending" ? null : <Step {...props} />;
}

export interface ThinkingStepDetailsProps {
  summary: string;
  details?: readonly string[];
  defaultOpen?: boolean;
  children?: ReactNode;
}

export function ThinkingStepDetails({ summary, details, defaultOpen = false, children }: ThinkingStepDetailsProps): ReactNode {
  const [open, setOpen] = useControllable(undefined, defaultOpen);
  const id = useId();
  return (
    <div data-part="details">
      <Disclosure open={open} panelId={id} onClick={() => setOpen(!open)}>
        {summary}
      </Disclosure>
      <Panel open={open} id={id}>
        {details?.map((line, index) => (
          <div key={index} data-part="detail">
            {line}
          </div>
        ))}
        {children}
      </Panel>
    </div>
  );
}

export function ThinkingStepSources({ children }: { children?: ReactNode }): ReactNode {
  return <div data-part="sources">{children}</div>;
}

export interface ThinkingStepSourceProps {
  children?: ReactNode;
  color?: BadgeProps["color"];
  delay?: number;
}

export function ThinkingStepSource({ children, color = "gray", delay = 0 }: ThinkingStepSourceProps): ReactNode {
  const options = useMemo(() => thinkingStepSourceEnter(delay), [delay]);
  const [ref] = useBehavior(itemBehavior, options);
  return (
    <span data-part="source" ref={ref}>
      <Badge size="compact" color={color}>
        {children}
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

export function ThinkingStepImage({ src, alt = "", caption, delay = 0 }: ThinkingStepImageProps): ReactNode {
  const options = useMemo(() => thinkingStepImageEnter(delay), [delay]);
  const [ref] = useBehavior(itemBehavior, options);
  return (
    <figure data-part="figure" ref={ref}>
      <span data-part="frame">
        <img src={src} alt={alt} />
      </span>
      {caption && <figcaption data-part="caption">{caption}</figcaption>}
    </figure>
  );
}
