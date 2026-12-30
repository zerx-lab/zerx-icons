import { cx } from "@zerx-ui/core/attrs";
import {
  fieldAttrs,
  fieldBehavior,
  fieldContentAttrs,
  fieldDescriptionAttrs,
  fieldErrorAttrs,
  fieldErrorIconAttrs,
  fieldErrorListAttrs,
  fieldErrorMessages,
  fieldErrorTextAttrs,
  fieldGroupAttrs,
  fieldLabelAttrs,
  fieldLegendAttrs,
  fieldSeparatorAttrs,
  fieldSeparatorContentAttrs,
  fieldSeparatorLineAttrs,
  fieldSetAttrs,
  fieldTitleAttrs,
  type FieldErrorItem,
  type FieldLegendVariant,
  type FieldOptions,
  type FieldOrientation,
} from "@zerx-ui/core/field";
import { circleAlert } from "@zerx-ui/core/glyphs";
import { children, createMemo, createUniqueId, For, Show, splitProps, type JSX } from "solid-js";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/field.css";

export type { FieldLegendVariant, FieldOrientation };

const NONE = {};

/** `children` 有没有可显示的内容。 */
function filled(content: JSX.Element): boolean {
  return content !== undefined && content !== null && content !== false && content !== "";
}

export type FieldProps = JSX.HTMLAttributes<HTMLDivElement> & FieldOptions;

export function Field(props: FieldProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "orientation",
    "invalid",
    "ariaLabel",
    "ariaLabelledby",
    "class",
    "ref",
  ]);
  const behavior = createBehavior(fieldBehavior, () => NONE);
  return (
    <div
      {...rest}
      {...domAttrs(
        fieldAttrs({
          orientation: local.orientation,
          invalid: local.invalid,
          ariaLabel: local.ariaLabel,
          ariaLabelledby: local.ariaLabelledby,
        }),
      )}
      class={cx("zx-field", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    />
  );
}

export type FieldSetProps = JSX.FieldsetHTMLAttributes<HTMLFieldSetElement>;

export function FieldSet(props: FieldSetProps): JSX.Element {
  const [local, rest] = splitProps(props, ["class"]);
  return <fieldset {...rest} {...domAttrs(fieldSetAttrs())} class={cx("zx-field", local.class)} />;
}

export type FieldLegendProps = JSX.HTMLAttributes<HTMLLegendElement> & {
  variant?: FieldLegendVariant;
};

export function FieldLegend(props: FieldLegendProps): JSX.Element {
  const [local, rest] = splitProps(props, ["variant", "class"]);
  return (
    <legend {...rest} {...domAttrs(fieldLegendAttrs({ variant: local.variant }))} class={cx("zx-field", local.class)} />
  );
}

export type FieldGroupProps = JSX.HTMLAttributes<HTMLDivElement>;

export function FieldGroup(props: FieldGroupProps): JSX.Element {
  const [local, rest] = splitProps(props, ["class"]);
  return <div {...rest} {...domAttrs(fieldGroupAttrs())} class={cx("zx-field", local.class)} />;
}

export type FieldContentProps = JSX.HTMLAttributes<HTMLDivElement>;

export function FieldContent(props: FieldContentProps): JSX.Element {
  const [local, rest] = splitProps(props, ["class"]);
  return <div {...rest} {...domAttrs(fieldContentAttrs())} class={cx("zx-field", local.class)} />;
}

export type FieldLabelProps = JSX.LabelHTMLAttributes<HTMLLabelElement> & {
  /** 与原生的 `for` 等价。 */
  htmlFor?: string;
};

export function FieldLabel(props: FieldLabelProps): JSX.Element {
  const [local, rest] = splitProps(props, ["htmlFor", "class"]);
  return <label {...rest} {...domAttrs(fieldLabelAttrs())} for={local.htmlFor} class={cx("zx-field", local.class)} />;
}

export type FieldTitleProps = JSX.HTMLAttributes<HTMLDivElement>;

export function FieldTitle(props: FieldTitleProps): JSX.Element {
  const [local, rest] = splitProps(props, ["class"]);
  return <div {...rest} {...domAttrs(fieldTitleAttrs())} class={cx("zx-field", local.class)} />;
}

export type FieldDescriptionProps = JSX.HTMLAttributes<HTMLParagraphElement>;

export function FieldDescription(props: FieldDescriptionProps): JSX.Element {
  const [local, rest] = splitProps(props, ["id", "class"]);
  const generated = createUniqueId();
  return (
    <p
      {...rest}
      {...domAttrs(fieldDescriptionAttrs({ id: local.id ?? generated }))}
      class={cx("zx-field", local.class)}
    />
  );
}

export type FieldSeparatorProps = JSX.HTMLAttributes<HTMLDivElement>;

export function FieldSeparator(props: FieldSeparatorProps): JSX.Element {
  const [local, rest] = splitProps(props, ["children", "class"]);
  const content = children(() => local.children);
  return (
    <div
      {...rest}
      {...domAttrs(fieldSeparatorAttrs({ content: filled(content()) }))}
      class={cx("zx-field", local.class)}
    >
      <span {...domAttrs(fieldSeparatorLineAttrs())} />
      <Show when={filled(content())}>
        <span {...domAttrs(fieldSeparatorContentAttrs())}>{content()}</span>
      </Show>
    </div>
  );
}

export type FieldErrorProps = JSX.HTMLAttributes<HTMLDivElement> & {
  errors?: ReadonlyArray<FieldErrorItem | undefined>;
};

export function FieldError(props: FieldErrorProps): JSX.Element {
  const [local, rest] = splitProps(props, ["children", "errors", "id", "class"]);
  const generated = createUniqueId();
  const own = children(() => local.children);
  const content = createMemo((): JSX.Element => {
    if (filled(own())) return own();
    const messages = fieldErrorMessages(local.errors);
    if (messages.length < 2) return messages[0];
    return (
      <ul {...domAttrs(fieldErrorListAttrs())}>
        <For each={messages}>{(message) => <li>{message}</li>}</For>
      </ul>
    );
  });
  return (
    <Show when={filled(content())}>
      <div
        {...rest}
        {...domAttrs(fieldErrorAttrs({ id: local.id ?? generated }))}
        class={cx("zx-field", local.class)}
      >
        <Icon glyph={circleAlert} strokeWidth={2} {...domAttrs(fieldErrorIconAttrs())} />
        <div {...domAttrs(fieldErrorTextAttrs())}>{content()}</div>
      </div>
    </Show>
  );
}
