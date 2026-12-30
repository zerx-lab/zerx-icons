import { Button, Tooltip } from "@zerx-ui/solid";

export default function Basic() {
  return (
    <Tooltip content="Save your changes">
      <Button variant="secondary">Save</Button>
    </Tooltip>
  );
}
