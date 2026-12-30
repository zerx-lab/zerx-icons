import { View } from "nsh";
import { ChatMessage } from "zerx-ui-nsh";

export default function Roles() {
  return (
    <View class="w-full max-w-[480px] gap-2">
      <ChatMessage from="user">This one is from you.</ChatMessage>
      <ChatMessage from="assistant">This one is from the assistant.</ChatMessage>
    </View>
  );
}
