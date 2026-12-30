import { cx } from "@zerx-ui/core/attrs";
import {
  buttonAttrs,
  buttonBehavior,
  buttonState,
  type ButtonOptions,
  type ButtonSize,
  type ButtonVariant,
} from "@zerx-ui/core/button";
import { children, createMemo, Show, splitProps, type JSX } from "solid-js";
import { Dynamic } from "solid-js/web";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import { KbdGroup } from "./kbd.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/button.css";

export type { ButtonSize, ButtonVariant };

export interface ButtonOwnProps extends Omit<ButtonOptions, "leadingIcon" | "trailingIcon"> {
  leadingIcon?: JSX.Element;
  trailingIcon?: JSX.Element;
}

/** 按钮与链接共用一套属性:传了 `href` 根元素就是 `<a>`,所以 `ref` 只承诺 `HTMLElement`。 */
export type ButtonProps = ButtonOwnProps &
  Omit<
    JSX.HTMLAttributes<HTMLElement> &
      Pick<
        JSX.ButtonHTMLAttributes<HTMLElement>,
        | "form"
        | "formaction"
        | "formenctype"
        | "formmethod"
        | "formnovalidate"
        | "formtarget"
        | "name"
        | "popovertarget"
        | "popovertargetaction"
        | "value"
      > &
      Pick<JSX.AnchorHTMLAttributes<HTMLElement>, "download" | "hreflang" | "ping" | "referrerPolicy" | "rel" | "target">,
    keyof ButtonOwnProps
  >;

export function Button(props: ButtonProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "variant",
    "size",
    "loading",
    "active",
    "disabled",
    "leadingIcon",
    "trailingIcon",
    "shortcut",
    "href",
    "external",
    "type",
    "label",
    "class",
    "children",
    "ref",
  ]);
  // 节点类的 prop 每读一次就新建一份 DOM,先解析成一份。
  const leading = children(() => local.leadingIcon);
  const trailing = children(() => local.trailingIcon);
  const options = (): ButtonOptions => ({
    variant: local.variant,
    size: local.size,
    loading: local.loading,
    active: local.active,
    disabled: local.disabled,
    leadingIcon: Boolean(leading()),
    trailingIcon: Boolean(trailing()),
    shortcut: local.shortcut,
    href: local.href,
    external: local.external,
    type: local.type,
    label: local.label,
  });
  const state = createMemo(() => buttonState(options()));
  const attrs = createMemo(() => domAttrs(buttonAttrs(options())));
  const behavior = createBehavior(buttonBehavior, () => ({ disabled: local.disabled, loading: local.loading }));

  return (
    <Dynamic
      // 断言只为类型:`a` 与 `button` 的属性类型取并集后对不上展开进来的属性。
      component={state().tag as "button"}
      {...rest}
      {...attrs()}
      {...state().native}
      class={cx("zx-button", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <span data-part="surface" aria-hidden="true" />
      <span data-part="content">
        <Show
          when={!state().iconOnly}
          fallback={<span data-part="icon">{local.children}</span>}
        >
          <Show when={state().leadingIcon}>
            <span data-part="leading-icon" aria-hidden="true">
              {leading()}
            </span>
          </Show>
          <span data-part="label">{local.children}</span>
          <Show when={state().trailingIcon}>
            <span data-part="trailing-icon" aria-hidden="true">
              {trailing()}
            </span>
          </Show>
          <Show when={state().caps.length > 0}>
            <KbdGroup data-part="shortcut" aria-hidden="true" keys={state().caps} tone={state().capTone} />
          </Show>
        </Show>
        <Show when={local.loading}>
          <span data-part="spinner" aria-hidden="true">
            <svg viewBox="0 0 16 16">
              <g>
                <circle cx="8" cy="8" r="6.25" pathLength="100" />
              </g>
            </svg>
          </span>
        </Show>
      </span>
    </Dynamic>
  );
}
