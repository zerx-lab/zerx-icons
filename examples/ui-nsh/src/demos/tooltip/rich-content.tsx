import { Button, Tooltip } from "zerx-ui-nsh";

export default function RichContent() {
  return (
    <Tooltip content="Sync paused" description="Resumes when you are back online.">
      <Button variant="secondary">Status</Button>
    </Tooltip>
  );
}
