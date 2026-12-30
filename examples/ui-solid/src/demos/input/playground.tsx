import { Input } from "@zerx-ui/solid";
import { mergeProps, Show } from "solid-js";

interface Props {
  type?: "text" | "email" | "password" | "number" | "file";
  size?: "default" | "compact";
  placeholder?: string;
  invalid?: boolean;
  disabled?: boolean;
  readOnly?: boolean;
}

export default function Playground(input: Props) {
  const props = mergeProps({ type: "text" as const, size: "default" as const, placeholder: "Type something" }, input);

  return (
    <div style={{ width: "320px", "max-width": "100%" }}>
      <Show when={props.type} keyed>
        {(type) => (
          <Input
            type={type}
            size={props.size}
            placeholder={props.placeholder}
            invalid={props.invalid}
            disabled={props.disabled}
            readOnly={props.readOnly}
            ariaLabel="Playground"
          />
        )}
      </Show>
    </div>
  );
}
