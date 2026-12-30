<script setup lang="ts">
import { InputMessage, InputMessageAttach } from "@zerx-ui/vue";
import { shallowRef } from "vue";

const value = shallowRef("");
const files = shallowRef<File[]>([]);

function send(): void {
  value.value = "";
  files.value = [];
}
</script>

<template>
  <div style="width: 100%; max-width: 520px">
    <InputMessage v-model:value="value" v-model:files="files" @send="send">
      <template #leftSlot><InputMessageAttach /></template>
    </InputMessage>
  </div>
</template>
