import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/button.css";
import { cx } from "@zerx-ui/core/attrs";
import { buttonAttrs, buttonBehavior, buttonState, type ButtonOptions } from "@zerx-ui/core/button";
import type { AnchorHTMLAttributes, ButtonHTMLAttributes, ReactNode, Ref } from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { KbdGroup } from "./kbd.tsx";

export type { ButtonSize, ButtonVariant } from "@zerx-ui/core/button";

export interface ButtonProps
  extends Omit<ButtonHTMLAttributes<HTMLElement>, "type" | "disabled">,
    Pick<AnchorHTMLAttributes<HTMLElement>, "download" | "hrefLang" | "referrerPolicy" | "rel" | "target">,
    Omit<ButtonOptions, "leadingIcon" | "trailingIcon"> {
  leadingIcon?: ReactNode;
  trailingIcon?: ReactNode;
  /** 根元素:`<button>`,有 `href` 时是 `<a>`。 */
  ref?: Ref<HTMLElement>;
}

export function Button({
  variant,
  size,
  loading,
  active,
  disabled,
  leadingIcon,
  trailingIcon,
  shortcut,
  href,
  external,
  type,
  label,
  className,
  children,
  ref,
  ...rest
}: ButtonProps): ReactNode {
  const options: ButtonOptions = {
    variant,
    size,
    loading,
    active,
    disabled,
    leadingIcon: Boolean(leadingIcon),
    trailingIcon: Boolean(trailingIcon),
    shortcut,
    href,
    external,
    type,
    label,
  };
  const state = buttonState(options);
  const attrs = reactProps(buttonAttrs(options));
  const [pressRef] = useBehavior(buttonBehavior, { disabled, loading });
  const rootRef = useMergedRefs<HTMLElement>(pressRef, ref);
  const Tag = state.tag;

  return (
    <Tag
      {...rest}
      {...attrs}
      {...state.native}
      className={cx(attrs.className, className)}
      ref={rootRef}
    >
      <span data-part="surface" aria-hidden="true" />
      <span data-part="content">
        {state.iconOnly ? (
          <span data-part="icon">{children}</span>
        ) : (
          <>
            {state.leadingIcon && (
              <span data-part="leading-icon" aria-hidden="true">
                {leadingIcon}
              </span>
            )}
            <span data-part="label">{children}</span>
            {state.trailingIcon && (
              <span data-part="trailing-icon" aria-hidden="true">
                {trailingIcon}
              </span>
            )}
            {state.caps.length > 0 && (
              <KbdGroup keys={state.caps} tone={state.capTone} data-part="shortcut" aria-hidden="true" />
            )}
          </>
        )}
        {loading && (
          <span data-part="spinner" aria-hidden="true">
            <svg viewBox="0 0 16 16">
              <g>
                <circle cx="8" cy="8" r="6.25" pathLength={100} />
              </g>
            </svg>
          </span>
        )}
      </span>
    </Tag>
  );
}
