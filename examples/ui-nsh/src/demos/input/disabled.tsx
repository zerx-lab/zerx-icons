import { View } from "nsh";
import { Input } from "zerx-ui-nsh";

export default function Disabled() {
  return (
    <View class="w-80 max-w-full">
      <Input placeholder="Read-only workspace" ariaLabel="Workspace" disabled />
    </View>
  );
}
