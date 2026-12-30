<script setup lang="ts">
import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { features } from "./features.ts";

const open = () => undefined;
</script>

<template>
  <div style="width: 100%; max-width: 520px">
    <CardGroup orientation="inline">
      <Card v-for="{ title, description, icon } in features" :key="title" @click="open">
        <CardMedia>
          <template #icon><Icon :glyph="icon" /></template>
        </CardMedia>
        <CardHeader>
          <CardTitle>{{ title }}</CardTitle>
          <CardDescription>{{ description }}</CardDescription>
        </CardHeader>
        <CardFooter>
          <CardButton @click="open">Open</CardButton>
        </CardFooter>
      </Card>
    </CardGroup>
  </div>
</template>
