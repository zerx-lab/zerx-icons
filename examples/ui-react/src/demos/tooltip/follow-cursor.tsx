import { Button, Tooltip } from "@zerx-ui/react";

export default function FollowCursor() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", alignItems: "flex-start", gap: 32 }}>
      <Tooltip content="Follows along x" followCursor="x">
        <Button variant="tertiary" style={{ width: 280, height: 64 }}>
          Wide area
        </Button>
      </Tooltip>
      <Tooltip content="Follows along y" followCursor="y" side="right">
        <Button variant="tertiary" style={{ width: 96, height: 180 }}>
          Tall area
        </Button>
      </Tooltip>
    </div>
  );
}
