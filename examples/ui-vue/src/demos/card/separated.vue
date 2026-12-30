<script setup lang="ts">
import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardImage, CardTitle } from "@zerx-ui/vue";
import art from "./art.svg";
import { features } from "./features.ts";

const open = () => undefined;
</script>

<template>
  <div style="width: 100%; max-width: 560px">
    <CardGroup orientation="inline" separated>
      <Card v-for="{ title, description } in features" :key="title" @click="open">
        <CardImage :src="art" />
        <CardHeader>
          <CardTitle>{{ title }}</CardTitle>
          <CardDescription>{{ description }}</CardDescription>
        </CardHeader>
        <CardFooter>
          <CardButton variant="primary" @click="open">Start</CardButton>
          <CardButton variant="secondary" @click="open">Details</CardButton>
          <CardButton @click="open">Open</CardButton>
        </CardFooter>
      </Card>
    </CardGroup>
  </div>
</template>
