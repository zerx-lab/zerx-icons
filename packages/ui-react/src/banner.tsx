import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/banner.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  bannerAttrs,
  bannerBehavior,
  bannerDismissAttrs,
  bannerGlyphs,
  bannerSurfaceAttrs,
  confirmationAnnounceAttrs,
  confirmationAttrs,
  confirmationResultAttrs,
  confirmationResultBehavior,
  type BannerMotion,
  type BannerOptions,
  type BannerStatus,
  type ConfirmationState,
} from "@zerx-ui/core/banner";
import { check, close, info } from "@zerx-ui/core/glyphs";
import {
  createContext,
  useContext,
  useId,
  useLayoutEffect,
  useState,
  type ComponentPropsWithRef,
  type ReactNode,
} from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs, type ReactAttrs } from "./adapter.ts";
import { Button, type ButtonProps } from "./button.tsx";
import { Icon } from "./icon.tsx";

export {
  bannerMotion,
  type BannerContrast,
  type BannerMotion,
  type BannerStatus,
  type BannerVariant,
  type ConfirmationState,
} from "@zerx-ui/core/banner";

/** `BannerDescription` 挂上时告诉横幅,操作区据此换到下方。 */
const DescribedContext = createContext<((described: boolean) => void) | null>(null);

function StatusIcon({ status = "default" }: { status?: BannerStatus }): ReactNode {
  if (status === "default") return <Icon glyph={info} />;
  const { shape, marks, stroked } = bannerGlyphs[status];
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path data-part="shape" data-stroked={stroked ? "" : undefined} d={shape} />
      {marks.map((mark) => (
        <path key={mark} data-part="mark" d={mark} />
      ))}
    </svg>
  );
}

type FrameProps = Omit<ComponentPropsWithRef<"div">, "role" | "title"> &
  BannerOptions & {
    open: boolean;
    motion?: BannerMotion;
    surface: ReactAttrs;
    icon?: ReactNode;
  };

/** Banner 与 Confirmation 共用的外层:占位行、动画层、图标。 */
function Frame({
  open,
  status,
  contrast,
  variant,
  size,
  motion,
  surface,
  icon,
  className,
  children,
  ref,
  ...props
}: FrameProps): ReactNode {
  const [held, setHeld] = useState(open);
  const [appear, setAppear] = useState(false);
  if (open && !held) setHeld(true);
  if (!open && !appear) setAppear(true);
  const [behaviorRef] = useBehavior(bannerBehavior, {
    open,
    variant,
    appear,
    motion,
    onExitComplete: () => setHeld(false),
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  if (!open && !held) return null;

  const attrs = reactProps(bannerAttrs({ status, contrast, variant, size }));
  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <div data-part="track">
        <div data-part="motion">
          <div {...surface}>
            <span data-part="icon" aria-hidden="true">
              {icon ?? <StatusIcon status={status} />}
            </span>
            {children}
          </div>
        </div>
      </div>
    </div>
  );
}

export interface BannerProps extends Omit<ComponentPropsWithRef<"div">, "title">, BannerOptions {
  /** 替换状态图标。 */
  icon?: ReactNode;
  dismissible?: boolean;
  /** 关闭按钮的可访问名称,默认 `Dismiss`。 */
  dismissLabel?: string;
  open?: boolean;
  /** 默认 `true`。 */
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  onDismiss?: () => void;
  motion?: BannerMotion;
}

export function Banner({
  dismissible,
  dismissLabel,
  open,
  defaultOpen = true,
  onOpenChange,
  onDismiss,
  role,
  status,
  children,
  ...props
}: BannerProps): ReactNode {
  const [shown, setShown] = useControllable(open, defaultOpen, onOpenChange);
  const [described, setDescribed] = useState(false);

  return (
    <Frame
      {...props}
      status={status}
      open={shown}
      surface={reactProps(bannerSurfaceAttrs({ status, role, described }))}
    >
      <DescribedContext value={setDescribed}>{children}</DescribedContext>
      {dismissible && (
        <button
          {...reactProps(bannerDismissAttrs(dismissLabel))}
          onClick={() => {
            onDismiss?.();
            setShown(false);
          }}
        >
          <Icon glyph={close} />
        </button>
      )}
    </Frame>
  );
}

export type BannerPartProps = ComponentPropsWithRef<"div">;

export function BannerTitle(props: BannerPartProps): ReactNode {
  return <div {...props} data-part="title" />;
}

export function BannerDescription(props: BannerPartProps): ReactNode {
  const described = useContext(DescribedContext);
  useLayoutEffect(() => {
    described?.(true);
    return () => described?.(false);
  }, [described]);
  return <div {...props} data-part="description" />;
}

export function BannerActions(props: BannerPartProps): ReactNode {
  return <div {...props} data-part="actions" />;
}

export type BannerActionProps = Omit<ButtonProps, "variant" | "size"> & {
  /** 默认 `secondary`,同时决定排列位置。 */
  variant?: "primary" | "secondary" | "ghost";
};

export function BannerAction({ variant = "secondary", ...props }: BannerActionProps): ReactNode {
  return <Button {...props} variant={variant} size="compact" />;
}

export interface ConfirmationProps extends Omit<ComponentPropsWithRef<"div">, "title" | "role"> {
  /** 能用批准或拒绝回答的问题。 */
  title: ReactNode;
  /** 批准后会做什么。 */
  description?: ReactNode;
  icon?: ReactNode;
  /** 默认 `requested`。 */
  state?: ConfirmationState;
  onApprove?: () => void;
  onDeny?: () => void;
  approveLabel?: string;
  denyLabel?: string;
  approvedLabel?: string;
  deniedLabel?: string;
  status?: BannerStatus;
  contrast?: BannerOptions["contrast"];
  size?: BannerOptions["size"];
}

function ConfirmationResult({ appear, approved, label }: { appear: boolean; approved: boolean; label: string }): ReactNode {
  const [ref] = useBehavior(confirmationResultBehavior, { appear });
  return (
    <div {...reactProps(confirmationResultAttrs())} ref={ref}>
      <Icon glyph={approved ? check : close} />
      <span>{label}</span>
    </div>
  );
}

export function Confirmation({
  title,
  description,
  state = "requested",
  onApprove,
  onDeny,
  approveLabel = "Approve",
  denyLabel = "Deny",
  approvedLabel = "Approved",
  deniedLabel = "Denied",
  ...props
}: ConfirmationProps): ReactNode {
  const base = useId();
  const ids = { title: `${base}title`, description: `${base}description` };
  const described = Boolean(description);
  // 只有亲眼见过提问的结果才播进场;一挂上就已回答的直接显示。
  const [asked, setAsked] = useState(state === "requested");
  if (state === "requested" && !asked) setAsked(true);
  const answer = state === "requested" ? "" : state === "approved" ? approvedLabel : deniedLabel;

  return (
    <Frame {...props} open surface={reactProps(confirmationAttrs(ids, described))}>
      <BannerTitle id={ids.title}>{title}</BannerTitle>
      {described && (
        <div data-part="description" id={ids.description}>
          {description}
        </div>
      )}
      <BannerActions>
        {state === "requested" ? (
          <>
            <BannerAction variant="primary" onClick={onApprove}>
              {approveLabel}
            </BannerAction>
            <BannerAction variant="ghost" onClick={onDeny}>
              {denyLabel}
            </BannerAction>
          </>
        ) : (
          <ConfirmationResult appear={asked} approved={state === "approved"} label={answer} />
        )}
      </BannerActions>
      <span {...reactProps(confirmationAnnounceAttrs())}>{answer}</span>
    </Frame>
  );
}
