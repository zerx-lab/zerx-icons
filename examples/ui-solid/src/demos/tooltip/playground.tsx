import { Button, Tooltip, type TooltipSide } from "@zerx-ui/solid";
import { mergeProps } from "solid-js";

interface Props {
  content?: string;
  shortcut?: string;
  side?: TooltipSide;
  sideOffset?: number;
  delayDuration?: number;
  followCursor?: "none" | "x" | "y";
  hoverable?: boolean;
}

export default function Playground(input: Props) {
  const props = mergeProps(
    {
      content: "Save your changes",
      shortcut: "",
      side: "top" as const,
      sideOffset: 8,
      delayDuration: 200,
      followCursor: "none" as const,
      hoverable: true,
    },
    input,
  );

  return (
    <Tooltip
      content={props.content}
      shortcut={props.shortcut}
      side={props.side}
      sideOffset={props.sideOffset}
      delayDuration={props.delayDuration}
      followCursor={props.followCursor === "none" ? undefined : props.followCursor}
      hoverable={props.hoverable}
    >
      <Button variant="secondary">Hover me</Button>
    </Tooltip>
  );
}
