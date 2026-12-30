import { Button, Tooltip } from "@zerx-ui/react";

export default function RichContent() {
  return (
    <Tooltip
      content={
        <span data-part="rich">
          <span>Sync paused</span>
          <span>Resumes when you are back online.</span>
        </span>
      }
    >
      <Button variant="secondary">Status</Button>
    </Tooltip>
  );
}
