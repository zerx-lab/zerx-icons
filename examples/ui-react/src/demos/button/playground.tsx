import { Button, type ButtonVariant } from "@zerx-ui/react";

interface Props {
  variant?: ButtonVariant;
  size?: "default" | "compact";
  label?: string;
  iconOnly?: boolean;
  leadingIcon?: boolean;
  trailing?: "none" | "icon" | "shortcut";
  loading?: boolean;
  active?: boolean;
  disabled?: boolean;
}

function Icon({ d }: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={d} />
    </svg>
  );
}

const plus = <Icon d="M12 5v14M5 12h14" />;
const arrow = <Icon d="M5 12h14M13 6l6 6-6 6" />;

export default function Playground({
  variant = "primary",
  size = "default",
  label = "Get started",
  iconOnly = false,
  leadingIcon = false,
  trailing = "none",
  loading = false,
  active = false,
  disabled = false,
}: Props) {
  return (
    <Button
      variant={variant}
      size={iconOnly ? (size === "compact" ? "icon-compact" : "icon") : size}
      label={iconOnly ? label : undefined}
      leadingIcon={leadingIcon && plus}
      trailingIcon={trailing === "icon" && arrow}
      shortcut={trailing === "shortcut" ? "⌘↵" : undefined}
      loading={loading}
      active={active}
      disabled={disabled}
    >
      {iconOnly ? plus : label}
    </Button>
  );
}
