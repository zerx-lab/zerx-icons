import {
  Button,
  CommandMenu,
  CommandMenuDialog,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
} from "@zerx-ui/react";
import { useState } from "react";
import { actions } from "./shared.ts";

export default function Dialog() {
  const [open, setOpen] = useState(false);

  return (
    <>
      <Button variant="secondary" shortcut="mod+p" onClick={() => setOpen(true)}>
        Open command menu
      </Button>
      <CommandMenuDialog open={open} onOpenChange={setOpen} shortcut="mod+p">
        <CommandMenu items={actions}>
          <CommandMenuInput />
          <CommandMenuList>
            <CommandMenuEmpty>No matching action</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter />
        </CommandMenu>
      </CommandMenuDialog>
    </>
  );
}
