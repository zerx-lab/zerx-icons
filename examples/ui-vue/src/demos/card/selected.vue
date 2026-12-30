<script setup lang="ts">
import { Card, CardDescription, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { ref } from "vue";
import { features } from "./features.ts";

const selected = ref(1);
</script>

<template>
  <div style="width: 100%; max-width: 520px">
    <CardGroup orientation="inline">
      <Card
        v-for="({ title, description, icon }, index) in features"
        :key="title"
        :label="title"
        :selected="index === selected"
        @click="selected = index"
      >
        <CardMedia>
          <template #icon><Icon :glyph="icon" /></template>
        </CardMedia>
        <CardHeader>
          <CardTitle>{{ title }}</CardTitle>
          <CardDescription>{{ description }}</CardDescription>
        </CardHeader>
      </Card>
    </CardGroup>
  </div>
</template>
