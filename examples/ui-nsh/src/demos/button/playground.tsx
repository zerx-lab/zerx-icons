import { Button, Icon } from "zerx-ui-nsh";

interface Props {
  variant?: "primary" | "secondary" | "tertiary" | "ghost" | "destructive";
  size?: "default" | "compact";
  label?: string;
  iconOnly?: boolean;
  leadingIcon?: boolean;
  trailing?: "none" | "icon" | "shortcut";
  loading?: boolean;
  active?: boolean;
  disabled?: boolean;
}

export default function Playground(props: Props) {
  const label = () => props.label ?? "Get started";
  const size = () => {
    const base = props.size ?? "default";
    if (!props.iconOnly) return base;
    return base === "compact" ? "icon-compact" : "icon";
  };
  return (
    <Button
      variant={props.variant ?? "primary"}
      size={size()}
      label={props.iconOnly ? label() : undefined}
      leadingIcon={props.leadingIcon ? <Icon name="plus" /> : undefined}
      trailingIcon={props.trailing === "icon" ? <Icon name="arrowRight" /> : undefined}
      shortcut={props.trailing === "shortcut" ? "⌘↵" : []}
      loading={props.loading ?? false}
      active={props.active ?? false}
      disabled={props.disabled ?? false}
    >
      {props.iconOnly ? <Icon name="plus" /> : label()}
    </Button>
  );
}
