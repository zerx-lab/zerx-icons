<script setup lang="ts">
import { Banner, BannerAction, BannerActions, BannerTitle, Button } from "@zerx-ui/vue";
import { ref } from "vue";
import Page from "./Page.vue";

const open = ref(true);
</script>

<template>
  <Page :height="300">
    <template #action>
      <Button variant="ghost" size="compact" @click="open = true">Replay</Button>
    </template>
    <template #banner>
      <Banner v-model:open="open" variant="fixed" status="warning" dismissible>
        <BannerTitle>Scheduled maintenance tonight at 22:00 UTC</BannerTitle>
        <BannerActions>
          <BannerAction>Details</BannerAction>
        </BannerActions>
      </Banner>
    </template>
  </Page>
</template>
