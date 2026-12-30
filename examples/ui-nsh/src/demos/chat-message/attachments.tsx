import { View } from "nsh";
import { ChatMessage } from "zerx-ui-nsh";
import { photo } from "../input-message/sample-files";

export default function Attachments() {
  return (
    <View class="w-full max-w-[480px] gap-2">
      <ChatMessage from="user" files={[photo]}>
        Can you use this as my avatar?
      </ChatMessage>
      <ChatMessage from="assistant">Yes, it crops cleanly into a circle.</ChatMessage>
    </View>
  );
}
