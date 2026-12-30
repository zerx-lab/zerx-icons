<script setup lang="ts">
import { Card, CardButton, CardContent, CardFeature, CardFooter, CardHeader, CardImage, CardTitle } from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { ref } from "vue";
import art from "./art.svg";
import { brush, grid } from "./features.ts";

const open = () => undefined;
const visible = ref(true);
</script>

<template>
  <CardButton v-if="!visible" variant="link" style="text-decoration-line: underline" @click="visible = true">Restore card</CardButton>
  <div v-else style="width: 100%; max-width: 300px">
    <Card dismissible style="border: 1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)" @dismiss="visible = false">
      <CardImage :src="art" />
      <CardHeader>
        <CardTitle>Try the new Card</CardTitle>
      </CardHeader>
      <CardContent>
        <CardFeature title="Sharp at any size" description="Built from tokens, so light, dark and every radius match">
          <template #icon><Icon :glyph="brush" /></template>
        </CardFeature>
        <CardFeature title="Three layouts" description="Stacked, inline or grid from one set of parts">
          <template #icon><Icon :glyph="grid" /></template>
        </CardFeature>
      </CardContent>
      <CardFooter>
        <CardButton variant="primary" @click="open">Start</CardButton>
        <CardButton @click="open">Details</CardButton>
      </CardFooter>
    </Card>
  </div>
</template>
