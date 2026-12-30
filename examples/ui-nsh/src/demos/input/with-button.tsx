import { View } from "nsh";
import { Button, Input } from "zerx-ui-nsh";

export default function WithButton() {
  return (
    <View class="w-96 max-w-full flex-row gap-2">
      <View class="min-w-0 flex-1">
        <Input type="email" placeholder="you@company.com" ariaLabel="Email" />
      </View>
      <Button>Subscribe</Button>
    </View>
  );
}
