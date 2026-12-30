import { View } from "nsh";
import { Textarea } from "zerx-ui-nsh";

export default function Basic() {
  return (
    <View class="w-96 max-w-full">
      <Textarea placeholder="Type your message here." ariaLabel="Message" />
    </View>
  );
}
