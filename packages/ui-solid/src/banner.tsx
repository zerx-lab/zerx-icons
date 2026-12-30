import { cx, type Attrs } from "@zerx-ui/core/attrs";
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
  children,
  createContext,
  createMemo,
  createSignal,
  createUniqueId,
  For,
  onCleanup,
  onMount,
  Show,
  splitProps,
  useContext,
  type JSX,
} from "solid-js";
import { createBehavior, createControllable, createHeld, domAttrs, mergeRefs } from "./adapter.ts";
import { Button, type ButtonProps } from "./button.tsx";
import { Icon } from "./icon.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/banner.css";

export {
  bannerMotion,
  type BannerContrast,
  type BannerMotion,
  type BannerStatus,
  type BannerVariant,
  type ConfirmationState,
} from "@zerx-ui/core/banner";

/** `BannerDescription` 挂上时告诉横幅,操作区据此换到下方。 */
const DescribedContext = createContext<(described: boolean) => void>();

function StatusIcon(props: { status?: BannerStatus }): JSX.Element {
  return (
    <Show
      when={props.status && props.status !== "default" ? bannerGlyphs[props.status] : undefined}
      keyed
      fallback={<Icon glyph={info} />}
    >
      {({ shape, marks, stroked }) => (
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path data-part="shape" data-stroked={stroked ? "" : undefined} d={shape} />
          <For each={marks}>{(mark) => <path data-part="mark" d={mark} />}</For>
        </svg>
      )}
    </Show>
  );
}

type FrameProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "role" | "title"> &
  BannerOptions & {
    open: boolean;
    motion?: BannerMotion;
    surface: Attrs;
    icon?: JSX.Element;
  };

/** Banner 与 Confirmation 共用的外层:占位行、动画层、图标。 */
function Frame(props: FrameProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "open",
    "status",
    "contrast",
    "variant",
    "size",
    "motion",
    "surface",
    "icon",
    "class",
    "children",
    "ref",
  ]);
  const { mounted, release } = createHeld(() => local.open);
  const appear = createMemo<boolean>((was) => was || !local.open, false);
  const behavior = createBehavior(bannerBehavior, () => ({
    open: local.open,
    variant: local.variant,
    appear: appear(),
    motion: local.motion,
    onExitComplete: release,
  }));

  return (
    <Show when={mounted()}>
      <div
        {...rest}
        {...domAttrs(
          bannerAttrs({ status: local.status, contrast: local.contrast, variant: local.variant, size: local.size }),
        )}
        class={cx("zx-banner", local.class)}
        ref={mergeRefs(behavior.ref, local.ref)}
      >
        <div data-part="track">
          <div data-part="motion">
            <div {...domAttrs(local.surface)}>
              <span data-part="icon" aria-hidden="true">
                {local.icon ?? <StatusIcon status={local.status} />}
              </span>
              {local.children}
            </div>
          </div>
        </div>
      </div>
    </Show>
  );
}

export type BannerProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "role" | "title"> &
  BannerOptions & {
    role?: string;
    /** 替换状态图标。 */
    icon?: JSX.Element;
    dismissible?: boolean;
    /** 关闭按钮的可访问名称,默认 `Dismiss`。 */
    dismissLabel?: string;
    open?: boolean;
    /** 默认 `true`。 */
    defaultOpen?: boolean;
    onOpenChange?: (open: boolean) => void;
    onDismiss?: () => void;
    motion?: BannerMotion;
  };

export function Banner(props: BannerProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "dismissible",
    "dismissLabel",
    "open",
    "defaultOpen",
    "onOpenChange",
    "onDismiss",
    "role",
    "status",
    "children",
  ]);
  const [shown, setShown] = createControllable(
    () => local.open,
    props.defaultOpen ?? true,
    (next) => local.onOpenChange?.(next),
  );
  const [described, setDescribed] = createSignal(false);

  return (
    <Frame
      {...rest}
      status={local.status}
      open={shown()}
      surface={bannerSurfaceAttrs({ status: local.status, role: local.role, described: described() })}
    >
      <DescribedContext.Provider value={setDescribed}>{local.children}</DescribedContext.Provider>
      <Show when={local.dismissible}>
        <button
          {...domAttrs(bannerDismissAttrs(local.dismissLabel))}
          onClick={() => {
            local.onDismiss?.();
            setShown(false);
          }}
        >
          <Icon glyph={close} />
        </button>
      </Show>
    </Frame>
  );
}

export type BannerPartProps = JSX.HTMLAttributes<HTMLDivElement>;

export function BannerTitle(props: BannerPartProps): JSX.Element {
  return <div {...props} data-part="title" />;
}

export function BannerDescription(props: BannerPartProps): JSX.Element {
  const described = useContext(DescribedContext);
  onMount(() => {
    described?.(true);
    onCleanup(() => described?.(false));
  });
  return <div {...props} data-part="description" />;
}

export function BannerActions(props: BannerPartProps): JSX.Element {
  return <div {...props} data-part="actions" />;
}

export type BannerActionProps = Omit<ButtonProps, "variant" | "size"> & {
  /** 默认 `secondary`,同时决定排列位置。 */
  variant?: "primary" | "secondary" | "ghost";
};

export function BannerAction(props: BannerActionProps): JSX.Element {
  return <Button {...props} variant={props.variant ?? "secondary"} size="compact" />;
}

export type ConfirmationProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "title" | "role"> & {
  /** 能用批准或拒绝回答的问题。 */
  title: JSX.Element;
  /** 批准后会做什么。 */
  description?: JSX.Element;
  icon?: JSX.Element;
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
};

function ConfirmationResult(props: { appear: boolean; approved: boolean; label: string }): JSX.Element {
  const behavior = createBehavior(confirmationResultBehavior, () => ({ appear: props.appear }));
  return (
    <div {...domAttrs(confirmationResultAttrs())} ref={behavior.ref}>
      <Icon glyph={props.approved ? check : close} />
      <span>{props.label}</span>
    </div>
  );
}

export function Confirmation(props: ConfirmationProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "title",
    "description",
    "state",
    "onApprove",
    "onDeny",
    "approveLabel",
    "denyLabel",
    "approvedLabel",
    "deniedLabel",
  ]);
  const base = createUniqueId();
  const ids = { title: `${base}title`, description: `${base}description` };
  const description = children(() => local.description);
  const state = () => local.state ?? "requested";
  // 只有亲眼见过提问的结果才播进场;一挂上就已回答的直接显示。
  const asked = createMemo<boolean>((was) => was || state() === "requested", false);
  const answer = () => {
    if (state() === "requested") return "";
    return state() === "approved" ? (local.approvedLabel ?? "Approved") : (local.deniedLabel ?? "Denied");
  };

  return (
    <Frame {...rest} open surface={confirmationAttrs(ids, Boolean(description()))}>
      <BannerTitle id={ids.title}>{local.title}</BannerTitle>
      <Show when={description()}>
        <div data-part="description" id={ids.description}>
          {description()}
        </div>
      </Show>
      <BannerActions>
        <Show
          when={state() === "requested"}
          fallback={<ConfirmationResult appear={asked()} approved={state() === "approved"} label={answer()} />}
        >
          <BannerAction variant="primary" onClick={() => local.onApprove?.()}>
            {local.approveLabel ?? "Approve"}
          </BannerAction>
          <BannerAction variant="ghost" onClick={() => local.onDeny?.()}>
            {local.denyLabel ?? "Deny"}
          </BannerAction>
        </Show>
      </BannerActions>
      <span {...domAttrs(confirmationAnnounceAttrs())}>{answer()}</span>
    </Frame>
  );
}
