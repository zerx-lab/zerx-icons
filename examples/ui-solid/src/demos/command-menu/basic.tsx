import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
} from "@zerx-ui/solid";
import { actions, panel } from "./shared.ts";

export default function Basic() {
  return (
    <div style={panel}>
      <CommandMenu items={actions}>
        <CommandMenuInput />
        <CommandMenuList>
          <CommandMenuEmpty>No matching action</CommandMenuEmpty>
        </CommandMenuList>
        <CommandMenuFooter />
      </CommandMenu>
    </div>
  );
}
