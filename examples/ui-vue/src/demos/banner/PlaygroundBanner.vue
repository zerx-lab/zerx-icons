<script setup lang="ts">
// `playground` 里的横幅:吸顶与页内两种布局共用。
import { Banner, BannerAction, BannerActions, BannerDescription, BannerTitle } from "@zerx-ui/vue";
import { computed } from "vue";

const copy = {
  default: {
    title: "A new version is ready",
    description: "Restart the app to finish updating.",
    actions: ["Restart", "Release notes", "Later"],
  },
  info: {
    title: "New components are available",
    description: "Run the install command again to get the latest versions.",
    actions: ["Copy command", "Changes", "Later"],
  },
  success: {
    title: "Your changes are live",
    description: "The site was published two minutes ago.",
    actions: ["View site", "Share", "Undo"],
  },
  warning: {
    title: "Scheduled maintenance tonight at 22:00 UTC",
    description: "The API will be read only for about fifteen minutes.",
    actions: ["Review plan", "Status page", "Remind me"],
  },
  error: {
    title: "The build failed",
    description: "Type errors in two files stopped the deploy.",
    actions: ["View logs", "Retry", "Ignore"],
  },
};

const open = defineModel<boolean>("open", { required: true });
const props = defineProps<{
  variant: "inline" | "fixed";
  status: "default" | "info" | "success" | "warning" | "error";
  contrast: "low" | "high";
  description: boolean;
  primaryAction: boolean;
  secondaryAction: boolean;
  ghostAction: boolean;
  dismissible: boolean;
}>();

const text = computed(() => copy[props.status]);
</script>

<template>
  <Banner
    v-model:open="open"
    :variant="props.variant"
    :status="props.status"
    :contrast="props.contrast"
    :dismissible="props.dismissible"
  >
    <BannerTitle>{{ text.title }}</BannerTitle>
    <BannerDescription v-if="props.description">{{ text.description }}</BannerDescription>
    <BannerActions v-if="props.primaryAction || props.secondaryAction || props.ghostAction">
      <BannerAction v-if="props.primaryAction" variant="primary">{{ text.actions[0] }}</BannerAction>
      <BannerAction v-if="props.secondaryAction">{{ text.actions[1] }}</BannerAction>
      <BannerAction v-if="props.ghostAction" variant="ghost">{{ text.actions[2] }}</BannerAction>
    </BannerActions>
  </Banner>
</template>
