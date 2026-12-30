import { View } from "nsh";
import { InputCopy } from "zerx-ui-nsh";

export default function Basic() {
  return (
    <View class="w-72 max-w-full">
      <InputCopy value="npm i ../zerx-ui/dist/ui-core.tgz ../zerx-ui/dist/ui-react.tgz" />
    </View>
  );
}
