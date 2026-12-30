import { Button, Tooltip } from "@zerx-ui/react";

export default function Basic() {
  return (
    <Tooltip content="Save your changes">
      <Button variant="secondary">Save</Button>
    </Tooltip>
  );
}
