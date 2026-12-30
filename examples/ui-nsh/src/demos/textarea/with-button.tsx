import { View } from "nsh";
import { Button, Textarea } from "zerx-ui-nsh";

export default function WithButton() {
  return (
    <View class="w-96 max-w-full gap-2">
      <Textarea placeholder="Type your message here." ariaLabel="Message" />
      <Button>Send message</Button>
    </View>
  );
}
