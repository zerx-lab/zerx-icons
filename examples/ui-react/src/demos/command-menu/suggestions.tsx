import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
} from "@zerx-ui/react";
import { actions, panel } from "./shared.ts";

const recent = ["search", "toggle-theme", "new-file"];

export default function Suggestions() {
  return (
    <div style={panel}>
      <CommandMenu items={actions} suggestions={recent} suggestionsLabel="Recent">
        <CommandMenuInput />
        <CommandMenuList>
          <CommandMenuEmpty>No matching action</CommandMenuEmpty>
        </CommandMenuList>
        <CommandMenuFooter />
      </CommandMenu>
    </div>
  );
}
