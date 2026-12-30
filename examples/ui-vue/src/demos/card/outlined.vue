<script setup lang="ts">
import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/vue";
import { features } from "./features.ts";
import logo from "./logo.svg";

const open = () => undefined;
</script>

<template>
  <div style="width: 100%; max-width: 520px">
    <CardGroup orientation="inline" border="outlined">
      <Card v-for="{ title, description } in features" :key="title" @click="open">
        <CardMedia :logo="logo" />
        <CardHeader>
          <CardTitle>{{ title }}</CardTitle>
          <CardDescription>{{ description }}</CardDescription>
        </CardHeader>
        <CardFooter>
          <CardButton variant="primary" @click="open">Start</CardButton>
        </CardFooter>
      </Card>
    </CardGroup>
  </div>
</template>
