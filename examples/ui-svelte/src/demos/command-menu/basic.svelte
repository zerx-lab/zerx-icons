<script lang="ts">
  import {
    CommandMenu,
    CommandMenuEmpty,
    CommandMenuFooter,
    CommandMenuInput,
    CommandMenuList,
  } from "@zerx-ui/svelte";
  import { actions, panel } from "./shared.ts";
</script>

<div style={panel}>
  <CommandMenu items={actions}>
    <CommandMenuInput />
    <CommandMenuList>
      <CommandMenuEmpty>No matching action</CommandMenuEmpty>
    </CommandMenuList>
    <CommandMenuFooter />
  </CommandMenu>
</div>
