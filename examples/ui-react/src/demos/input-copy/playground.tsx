import { InputCopy, type InputCopyAlign, type InputCopyVariant } from "@zerx-ui/react";

interface Props {
  value?: string;
  label?: string;
  variant?: InputCopyVariant;
  align?: InputCopyAlign;
  size?: "default" | "compact";
  disabled?: boolean;
}

export default function Playground({
  value = "npm install @zerx-ui/react",
  label = "Install command",
  variant = "icon",
  align = "right",
  size = "default",
  disabled = false,
}: Props) {
  return (
    <div style={{ width: 288, maxWidth: "100%" }}>
      <InputCopy
        key={variant}
        value={value}
        label={label || undefined}
        variant={variant}
        align={align}
        size={size}
        disabled={disabled}
      />
    </div>
  );
}
