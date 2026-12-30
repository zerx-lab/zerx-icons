import { Button, KbdGroup } from "@zerx-ui/react";

export default function Inverted() {
  return <Button trailingIcon={<KbdGroup keys="mod+enter" tone="inverted" />}>Send</Button>;
}
