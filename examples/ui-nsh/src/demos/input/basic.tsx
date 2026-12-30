import { View } from "nsh";
import { Input } from "zerx-ui-nsh";

export default function Basic() {
  return (
    <View class="w-80 max-w-full">
      <Input type="email" placeholder="you@company.com" ariaLabel="Email" />
    </View>
  );
}
