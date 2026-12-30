import { Input } from "@zerx-ui/react";

interface Props {
  type?: "text" | "email" | "password" | "number" | "file";
  size?: "default" | "compact";
  placeholder?: string;
  invalid?: boolean;
  disabled?: boolean;
  readOnly?: boolean;
}

export default function Playground({
  type = "text",
  size = "default",
  placeholder = "Type something",
  invalid = false,
  disabled = false,
  readOnly = false,
}: Props) {
  return (
    <div style={{ width: 320, maxWidth: "100%" }}>
      <Input
        key={type}
        type={type}
        size={size}
        placeholder={placeholder}
        invalid={invalid}
        disabled={disabled}
        readOnly={readOnly}
        ariaLabel="Playground"
      />
    </div>
  );
}
