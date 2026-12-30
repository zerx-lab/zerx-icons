<script lang="ts">
  import {
    CommandMenu,
    CommandMenuEmpty,
    CommandMenuFooter,
    CommandMenuInput,
    CommandMenuList,
  } from "@zerx-ui/svelte";
  import { actions, panel } from "./shared.ts";

  const recent = ["search", "toggle-theme", "new-file"];
</script>

<div style={panel}>
  <CommandMenu items={actions} suggestions={recent} suggestionsLabel="Recent">
    <CommandMenuInput />
    <CommandMenuList>
      <CommandMenuEmpty>No matching action</CommandMenuEmpty>
    </CommandMenuList>
    <CommandMenuFooter />
  </CommandMenu>
</div>
