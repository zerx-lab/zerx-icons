<script lang="ts">
  import {
    Button,
    CommandMenu,
    CommandMenuDialog,
    CommandMenuEmpty,
    CommandMenuFooter,
    CommandMenuInput,
    CommandMenuList,
  } from "@zerx-ui/svelte";
  import { actions } from "./shared.ts";

  let open = $state(false);
</script>

<Button variant="secondary" shortcut="mod+p" onClick={() => (open = true)}>Open command menu</Button>
<CommandMenuDialog bind:open shortcut="mod+p">
  <CommandMenu items={actions}>
    <CommandMenuInput />
    <CommandMenuList>
      <CommandMenuEmpty>No matching action</CommandMenuEmpty>
    </CommandMenuList>
    <CommandMenuFooter />
  </CommandMenu>
</CommandMenuDialog>
