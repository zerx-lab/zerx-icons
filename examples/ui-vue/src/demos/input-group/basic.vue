<script setup lang="ts">
import { InputField, InputGroup } from "@zerx-ui/vue";
</script>

<template>
  <InputGroup>
    <InputField label="Search" placeholder="Search teamspaces…">
      <template #icon>
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0zM15.2 15.2L20 20" />
        </svg>
      </template>
    </InputField>
  </InputGroup>
</template>
