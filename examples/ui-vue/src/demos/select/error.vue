<script setup lang="ts">
import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/vue";
import { ref } from "vue";

const role = ref("");
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 268px">
    <Select v-model:value="role" required>
      <SelectTrigger
        aria-label="Role"
        placeholder="Select a role"
        :error="role ? undefined : 'Choose a role to continue.'"
        style="width: 240px"
      />
      <SelectContent>
        <SelectItem value="admin" label="Administrator" />
        <SelectItem value="editor" label="Editor" />
        <SelectItem value="viewer" label="Viewer" />
      </SelectContent>
    </Select>
  </div>
</template>
