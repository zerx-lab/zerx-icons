import { Button, KbdGroup } from "zerx-ui-nsh";

export default function Inverted() {
  return <Button trailingIcon={<KbdGroup keys="mod+enter" tone="inverted" />}>Send</Button>;
}
