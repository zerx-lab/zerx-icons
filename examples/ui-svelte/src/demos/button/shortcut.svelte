<script lang="ts">
  import { Button } from "@zerx-ui/svelte";
</script>

<div style="display: flex; flex-wrap: wrap; gap: 8px">
  <Button shortcut="⌘↵">Insert</Button>
  <Button variant="secondary" shortcut="⌘K">Find</Button>
  <Button variant="tertiary" shortcut={["Ctrl", "S"]}>Save</Button>
</div>
