import { Textarea } from "@zerx-ui/solid";
import { mergeProps } from "solid-js";

interface Props {
  size?: "default" | "compact";
  placeholder?: string;
  invalid?: boolean;
  disabled?: boolean;
  readOnly?: boolean;
}

export default function Playground(input: Props) {
  const props = mergeProps({ size: "default" as const, placeholder: "Type your message here." }, input);

  return (
    <div style={{ width: "384px", "max-width": "100%" }}>
      <Textarea
        size={props.size}
        placeholder={props.placeholder}
        invalid={props.invalid}
        disabled={props.disabled}
        readOnly={props.readOnly}
        ariaLabel="Message"
      />
    </div>
  );
}
