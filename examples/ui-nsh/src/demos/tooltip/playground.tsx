import { Button, Tooltip, type TooltipSide } from "zerx-ui-nsh";

interface Props {
  content?: string;
  shortcut?: string;
  side?: TooltipSide;
  sideOffset?: number;
  delayDuration?: number;
  followCursor?: "none" | "x" | "y";
  hoverable?: boolean;
}

export default function Playground(props: Props) {
  return (
    <Tooltip
      content={props.content ?? "Save your changes"}
      shortcut={props.shortcut ?? ""}
      side={props.side ?? "top"}
      sideOffset={props.sideOffset ?? 8}
      delayDuration={props.delayDuration ?? 200}
      followCursor={props.followCursor === "none" ? null : (props.followCursor ?? null)}
      hoverable={props.hoverable ?? true}
    >
      <Button variant="secondary">Hover me</Button>
    </Tooltip>
  );
}
