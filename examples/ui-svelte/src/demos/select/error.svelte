<script lang="ts">
  import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
  } from "@zerx-ui/svelte";

  let role = $state("");
</script>

<div style="display: flex; justify-content: center; align-items: flex-start; height: 268px">
  <Select bind:value={role} required>
    <SelectTrigger
      aria-label="Role"
      placeholder="Select a role"
      error={role ? undefined : "Choose a role to continue."}
      style="width: 240px"
    />
    <SelectContent>
      <SelectItem value="admin" label="Administrator" />
      <SelectItem value="editor" label="Editor" />
      <SelectItem value="viewer" label="Viewer" />
    </SelectContent>
  </Select>
</div>
