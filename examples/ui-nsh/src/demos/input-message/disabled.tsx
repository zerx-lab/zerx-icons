import { View } from "nsh";
import { InputMessage } from "zerx-ui-nsh";

export default function Disabled() {
  return (
    <View class="w-full max-w-[520px]">
      <InputMessage disabled defaultValue="This conversation has been archived." />
    </View>
  );
}
