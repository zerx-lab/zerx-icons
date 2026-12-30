import { View } from "nsh";
import { InputCopy } from "zerx-ui-nsh";

export default function WithLabel() {
  return (
    <View class="w-72 max-w-full">
      <InputCopy label="Install command" value="npm i ../zerx-ui/dist/ui-core.tgz ../zerx-ui/dist/ui-react.tgz" />
    </View>
  );
}
