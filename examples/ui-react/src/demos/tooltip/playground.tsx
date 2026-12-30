import { Button, Tooltip, type TooltipSide } from "@zerx-ui/react";

interface Props {
  content?: string;
  shortcut?: string;
  side?: TooltipSide;
  sideOffset?: number;
  delayDuration?: number;
  followCursor?: "none" | "x" | "y";
  hoverable?: boolean;
}

export default function Playground({
  content = "Save your changes",
  shortcut = "",
  side = "top",
  sideOffset = 8,
  delayDuration = 200,
  followCursor = "none",
  hoverable = true,
}: Props) {
  return (
    <Tooltip
      content={content}
      shortcut={shortcut}
      side={side}
      sideOffset={sideOffset}
      delayDuration={delayDuration}
      followCursor={followCursor === "none" ? undefined : followCursor}
      hoverable={hoverable}
    >
      <Button variant="secondary">Hover me</Button>
    </Tooltip>
  );
}
