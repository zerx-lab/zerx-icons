import { Button, Tooltip } from "zerx-ui-nsh";

export default function Basic() {
  return (
    <Tooltip content="Save your changes">
      <Button variant="secondary">Save</Button>
    </Tooltip>
  );
}
