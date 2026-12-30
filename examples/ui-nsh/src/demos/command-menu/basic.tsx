import { View } from "nsh";
import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  Surface,
} from "zerx-ui-nsh";
import { actions, panel } from "./shared";

export default function Basic() {
  return (
    <View class="w-full items-center">
      <Surface offset={2} class={panel}>
        <CommandMenu items={actions}>
          <CommandMenuInput />
          <CommandMenuList>
            <CommandMenuEmpty>No matching action</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter />
        </CommandMenu>
      </Surface>
    </View>
  );
}
