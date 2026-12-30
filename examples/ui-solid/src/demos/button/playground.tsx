import { Button, type ButtonVariant } from "@zerx-ui/solid";
import { mergeProps } from "solid-js";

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

function Icon(props: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d={props.d} />
    </svg>
  );
}

const PLUS = "M12 5v14M5 12h14";
const ARROW = "M5 12h14M13 6l6 6-6 6";

export default function Playground(input: Props) {
  const props = mergeProps(
    { variant: "primary" as const, size: "default" as const, label: "Get started", trailing: "none" as const },
    input,
  );

  return (
    <Button
      variant={props.variant}
      size={props.iconOnly ? (props.size === "compact" ? "icon-compact" : "icon") : props.size}
      label={props.iconOnly ? props.label : undefined}
      leadingIcon={props.leadingIcon && <Icon d={PLUS} />}
      trailingIcon={props.trailing === "icon" && <Icon d={ARROW} />}
      shortcut={props.trailing === "shortcut" ? "⌘↵" : undefined}
      loading={props.loading}
      active={props.active}
      disabled={props.disabled}
    >
      {props.iconOnly ? <Icon d={PLUS} /> : props.label}
    </Button>
  );
}
