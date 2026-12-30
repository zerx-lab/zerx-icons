<script setup lang="ts">
import { InputMessage } from "@zerx-ui/vue";
import { shallowRef } from "vue";

const suggestions = [
  "Summarize the last release notes",
  "Draft a reply to the design review",
  "Explain how the spring tiers differ",
  "Plan the next sprint in five bullets",
];

const value = shallowRef("");
const sent = shallowRef(["Make this composer feel lighter"]);

function send(text: string): void {
  sent.value = [...sent.value, text];
  value.value = "";
}
</script>

<template>
  <div style="display: flex; flex-direction: column; justify-content: flex-start; width: 100%; max-width: 520px; height: 320px">
    <InputMessage
      v-model:value="value"
      placeholder-suggestion="What changed since yesterday?"
      :suggestions="suggestions"
      :history="sent"
      @send="send"
    />
  </div>
</template>
