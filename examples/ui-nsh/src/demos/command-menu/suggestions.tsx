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

const recent = ["search", "toggle-theme", "new-file"];

export default function Suggestions() {
  return (
    <View class="w-full items-center">
      <Surface offset={2} class={panel}>
        <CommandMenu items={actions} suggestions={recent} suggestionsLabel="Recent">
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
