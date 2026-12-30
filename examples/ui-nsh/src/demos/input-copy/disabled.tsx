import { View } from "nsh";
import { InputCopy } from "zerx-ui-nsh";

export default function Disabled() {
  return (
    <View class="w-72 max-w-full">
      <InputCopy label="Invite code" value="ABCD-1234-EFGH" disabled />
    </View>
  );
}
