import { Button, Tooltip } from "@zerx-ui/solid";

export default function FollowCursor() {
  return (
    <div style={{ display: "flex", "flex-wrap": "wrap", "align-items": "flex-start", gap: "32px" }}>
      <Tooltip content="Follows along x" followCursor="x">
        <Button variant="tertiary" style={{ width: "280px", height: "64px" }}>
          Wide area
        </Button>
      </Tooltip>
      <Tooltip content="Follows along y" followCursor="y" side="right">
        <Button variant="tertiary" style={{ width: "96px", height: "180px" }}>
          Tall area
        </Button>
      </Tooltip>
    </div>
  );
}
