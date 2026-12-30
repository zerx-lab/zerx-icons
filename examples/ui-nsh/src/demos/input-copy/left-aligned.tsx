import { View } from "nsh";
import { InputCopy } from "zerx-ui-nsh";

const command = "npm i ../zerx-ui/dist/ui-core.tgz ../zerx-ui/dist/ui-react.tgz";

export default function LeftAligned() {
  return (
    <View class="w-72 max-w-full gap-4">
      <InputCopy align="left" value={command} />
      <InputCopy align="left" variant="button" value={command} />
    </View>
  );
}
