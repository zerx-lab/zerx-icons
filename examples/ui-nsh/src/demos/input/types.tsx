import { View } from "nsh";
import { Input } from "zerx-ui-nsh";

export default function Types() {
  return (
    <View class="w-80 max-w-full gap-3">
      <Input type="password" placeholder="Password" ariaLabel="Password" />
      <Input type="number" placeholder="Seats" ariaLabel="Seats" min={1} />
      <Input type="file" ariaLabel="Attachment" />
    </View>
  );
}
