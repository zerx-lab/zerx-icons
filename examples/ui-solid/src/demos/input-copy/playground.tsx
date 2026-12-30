import { InputCopy, type InputCopyAlign, type InputCopyVariant } from "@zerx-ui/solid";
import { mergeProps, Show } from "solid-js";

interface Props {
  value?: string;
  label?: string;
  variant?: InputCopyVariant;
  align?: InputCopyAlign;
  size?: "default" | "compact";
  disabled?: boolean;
}

export default function Playground(input: Props) {
  const props = mergeProps(
    {
      value: "npm install @zerx-ui/react",
      label: "Install command",
      variant: "icon" as const,
      align: "right" as const,
      size: "default" as const,
    },
    input,
  );

  return (
    <div style={{ width: "288px", "max-width": "100%" }}>
      <Show when={props.variant} keyed>
        {(variant) => (
          <InputCopy
            value={props.value}
            label={props.label || undefined}
            variant={variant}
            align={props.align}
            size={props.size}
            disabled={props.disabled}
          />
        )}
      </Show>
    </div>
  );
}
