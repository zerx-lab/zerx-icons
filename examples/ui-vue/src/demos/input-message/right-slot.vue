<script setup lang="ts">
import { Button, InputMessage } from "@zerx-ui/vue";
import { shallowRef } from "vue";

const MODELS = ["Fast", "Balanced", "Thorough"];

const value = shallowRef("");
const model = shallowRef(1);
</script>

<template>
  <div style="width: 100%; max-width: 520px">
    <InputMessage v-model:value="value" @send="value = ''">
      <template #rightSlot>
        <Button variant="ghost" size="compact" @click="model = (model + 1) % MODELS.length">{{ MODELS[model] }}</Button>
      </template>
    </InputMessage>
  </div>
</template>
