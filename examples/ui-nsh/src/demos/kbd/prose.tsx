import { Text } from "nsh";
import { Kbd, KbdGroup } from "zerx-ui-nsh";

export default function Prose() {
  return (
    <Text class="max-w-96 text-sm leading-6">
      Open search with <KbdGroup keys="mod+k" />, or tap <Kbd>/</Kbd> when no field has focus.
    </Text>
  );
}
