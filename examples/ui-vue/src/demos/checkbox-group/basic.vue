<script setup lang="ts">
import { CheckboxGroup, CheckboxItem } from "@zerx-ui/vue";
</script>

<template>
  <CheckboxGroup aria-label="Notification channels" :default-value="['email']">
    <CheckboxItem value="email" label="Email" />
    <CheckboxItem value="push" label="Push" />
    <CheckboxItem value="sms" label="SMS" />
    <CheckboxItem value="in-app" label="In-app" />
  </CheckboxGroup>
</template>
