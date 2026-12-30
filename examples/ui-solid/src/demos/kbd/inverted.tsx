import { Button, KbdGroup } from "@zerx-ui/solid";

export default function Inverted() {
  return <Button trailingIcon={<KbdGroup keys="mod+enter" tone="inverted" />}>Send</Button>;
}
