import { Button, Tooltip } from "@zerx-ui/solid";

export default function Delay() {
  return (
    <div style={{ display: "flex", gap: "8px" }}>
      <Tooltip content="Opens at once" delayDuration={0}>
        <Button variant="secondary">No delay</Button>
      </Tooltip>
      <Tooltip content="Opens after half a second" delayDuration={500}>
        <Button variant="secondary">500ms</Button>
      </Tooltip>
    </div>
  );
}
