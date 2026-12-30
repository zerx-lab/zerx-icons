import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/field.css";
import { cx, type Attrs } from "@zerx-ui/core/attrs";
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
} from "@zerx-ui/core/field";
import { circleAlert } from "@zerx-ui/core/glyphs";
import { useId, type FieldsetHTMLAttributes, type HTMLAttributes, type LabelHTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";

export type { FieldLegendVariant, FieldOrientation } from "@zerx-ui/core/field";

const NONE = {};

/** core 的属性函数结果接上调用方的类名。 */
function partProps(attrs: Attrs, className: string | undefined) {
  const props = reactProps(attrs);
  props.className = cx(props.className, className);
  return props;
}

export interface FieldProps extends HTMLAttributes<HTMLDivElement>, FieldOptions {
  ref?: Ref<HTMLDivElement>;
}

export function Field({
  orientation,
  invalid,
  ariaLabel,
  ariaLabelledby,
  className,
  ref,
  ...props
}: FieldProps): ReactNode {
  const [fieldRef] = useBehavior(fieldBehavior, NONE);
  const rootRef = useMergedRefs<HTMLDivElement>(fieldRef, ref);
  return (
    <div
      {...props}
      {...partProps(fieldAttrs({ orientation, invalid, ariaLabel, ariaLabelledby }), className)}
      ref={rootRef}
    />
  );
}

export type FieldSetProps = FieldsetHTMLAttributes<HTMLFieldSetElement> & { ref?: Ref<HTMLFieldSetElement> };

export function FieldSet({ className, ...props }: FieldSetProps): ReactNode {
  return <fieldset {...props} {...partProps(fieldSetAttrs(), className)} />;
}

export type FieldLegendProps = HTMLAttributes<HTMLLegendElement> & {
  variant?: FieldLegendVariant;
  ref?: Ref<HTMLLegendElement>;
};

export function FieldLegend({ variant, className, ...props }: FieldLegendProps): ReactNode {
  return <legend {...props} {...partProps(fieldLegendAttrs({ variant }), className)} />;
}

export type FieldDivProps = HTMLAttributes<HTMLDivElement> & { ref?: Ref<HTMLDivElement> };
export type FieldGroupProps = FieldDivProps;
export type FieldContentProps = FieldDivProps;
export type FieldTitleProps = FieldDivProps;
export type FieldSeparatorProps = FieldDivProps;

export function FieldGroup({ className, ...props }: FieldGroupProps): ReactNode {
  return <div {...props} {...partProps(fieldGroupAttrs(), className)} />;
}

export function FieldContent({ className, ...props }: FieldContentProps): ReactNode {
  return <div {...props} {...partProps(fieldContentAttrs(), className)} />;
}

export type FieldLabelProps = LabelHTMLAttributes<HTMLLabelElement> & { ref?: Ref<HTMLLabelElement> };

export function FieldLabel({ className, ...props }: FieldLabelProps): ReactNode {
  return <label {...props} {...partProps(fieldLabelAttrs(), className)} />;
}

export function FieldTitle({ className, ...props }: FieldTitleProps): ReactNode {
  return <div {...props} {...partProps(fieldTitleAttrs(), className)} />;
}

export type FieldDescriptionProps = HTMLAttributes<HTMLParagraphElement> & { ref?: Ref<HTMLParagraphElement> };

export function FieldDescription({ id, className, ...props }: FieldDescriptionProps): ReactNode {
  const generated = useId();
  return <p {...props} {...partProps(fieldDescriptionAttrs({ id: id ?? generated }), className)} />;
}

export function FieldSeparator({ children, className, ...props }: FieldSeparatorProps): ReactNode {
  const content = children !== undefined && children !== null && children !== false && children !== "";
  return (
    <div {...props} {...partProps(fieldSeparatorAttrs({ content }), className)}>
      <span {...reactProps(fieldSeparatorLineAttrs())} />
      {content && <span {...reactProps(fieldSeparatorContentAttrs())}>{children}</span>}
    </div>
  );
}

export type FieldErrorProps = FieldDivProps & { errors?: ReadonlyArray<FieldErrorItem | undefined> };

export function FieldError({ children, errors, id, className, ...props }: FieldErrorProps): ReactNode {
  const generated = useId();
  let content = children;
  if (content === undefined || content === null || content === false || content === "") {
    const messages = fieldErrorMessages(errors);
    if (messages.length === 0) return null;
    content =
      messages.length === 1 ? (
        messages[0]
      ) : (
        <ul {...reactProps(fieldErrorListAttrs())}>
          {messages.map((message) => (
            <li key={message}>{message}</li>
          ))}
        </ul>
      );
  }
  return (
    <div {...props} {...partProps(fieldErrorAttrs({ id: id ?? generated }), className)}>
      <Icon glyph={circleAlert} strokeWidth={2} {...reactProps(fieldErrorIconAttrs())} />
      <div {...reactProps(fieldErrorTextAttrs())}>{content}</div>
    </div>
  );
}
