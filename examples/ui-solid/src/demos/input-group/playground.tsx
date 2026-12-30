import { InputField, InputGroup } from "@zerx-ui/solid";

function MailIcon() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM3.5 7.5L12 13l8.5-5.5" />
    </svg>
  );
}

interface Props {
  size?: "default" | "compact";
  label?: string;
  placeholder?: string;
  error?: string;
  labelHidden?: boolean;
  disabled?: boolean;
}

export default function Playground({
  size = "default",
  label = "Email",
  placeholder = "you@example.com",
  error = "",
  labelHidden = false,
  disabled = false,
}: Props) {
  return (
    <InputGroup size={size}>
      <InputField
        label={label}
        labelHidden={labelHidden}
        placeholder={placeholder}
        error={error || undefined}
        disabled={disabled}
        icon={<MailIcon />}
      />
    </InputGroup>
  );
}
