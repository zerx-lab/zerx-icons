import { View } from "nsh";
import { Textarea } from "zerx-ui-nsh";

export default function Disabled() {
  return (
    <View class="w-96 max-w-full">
      <Textarea placeholder="Comments are closed." ariaLabel="Comment" disabled />
    </View>
  );
}
