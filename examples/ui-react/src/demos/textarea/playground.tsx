import { Textarea } from "@zerx-ui/react";

interface Props {
  size?: "default" | "compact";
  placeholder?: string;
  invalid?: boolean;
  disabled?: boolean;
  readOnly?: boolean;
}

export default function Playground({
  size = "default",
  placeholder = "Type your message here.",
  invalid = false,
  disabled = false,
  readOnly = false,
}: Props) {
  return (
    <div style={{ width: 384, maxWidth: "100%" }}>
      <Textarea
        size={size}
        placeholder={placeholder}
        invalid={invalid}
        disabled={disabled}
        readOnly={readOnly}
        ariaLabel="Message"
      />
    </div>
  );
}
