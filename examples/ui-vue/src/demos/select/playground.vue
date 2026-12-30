<script setup lang="ts">
import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/vue";

const props = defineProps<{
  variant?: "bordered" | "borderless";
  icon?: boolean;
  error?: boolean;
  disabled?: boolean;
}>();

const folder = "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z";
const projects = [
  ["website", "Website"],
  ["mobile", "Mobile app"],
  ["api", "Public API"],
  ["docs", "Documentation"],
] as const;
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 388px">
    <Select :disabled="props.disabled">
      <SelectTrigger
        :variant="props.variant"
        aria-label="Project"
        placeholder="Choose a project"
        :error="props.error ? 'Choose a project to continue.' : undefined"
        style="width: 220px"
      >
        <template v-if="props.icon" #icon>
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
            <path :d="folder" />
          </svg>
        </template>
      </SelectTrigger>
      <SelectContent>
        <SelectItem v-for="[value, label] in projects" :key="value" :value="value" :label="label">
          <template v-if="props.icon" #icon>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
              <path :d="folder" />
            </svg>
          </template>
        </SelectItem>
      </SelectContent>
    </Select>
  </div>
</template>
