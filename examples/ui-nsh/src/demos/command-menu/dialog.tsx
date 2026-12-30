import { signal, View } from "nsh";
import {
  Button,
  CommandMenu,
  CommandMenuDialog,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
} from "zerx-ui-nsh";
import { actions } from "./shared";

export default function Dialog() {
  const open = signal(false);

  return (
    <View class="items-center">
      <Button variant="secondary" shortcut="mod+p" onClick={() => open.set(true)}>
        Open command menu
      </Button>
      <CommandMenuDialog open={open()} onOpenChange={(event) => open.set(event.value)} shortcut="mod+p">
        <CommandMenu items={actions}>
          <CommandMenuInput />
          <CommandMenuList>
            <CommandMenuEmpty>No matching action</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter />
        </CommandMenu>
      </CommandMenuDialog>
    </View>
  );
}
