<script setup lang="ts">
import { AskUserQuestions, type AskUserAnswers, type AskUserQuestion } from "@zerx-ui/vue";
import { computed, shallowRef } from "vue";
import { Replay } from "./replay.ts";

const questions: AskUserQuestion[] = [
  { id: "theme", title: "Which theme do you prefer?", options: [{ id: "light", title: "Light" }, { id: "dark", title: "Dark" }] },
  { id: "density", title: "How dense should lists be?", options: [{ id: "default", title: "Comfortable" }, { id: "compact", title: "Compact" }] },
  { id: "start", title: "Where do you want to start?", options: [{ id: "blank", title: "Blank project" }, { id: "template", title: "Template" }] },
];

const index = shallowRef(0);
const answers = shallowRef<AskUserAnswers>({});
const answered = computed(() => Object.values(answers.value).filter((answer) => !answer.skipped).length);

/** 重放时受控状态一并清空。 */
function reset(): void {
  index.value = 0;
  answers.value = {};
}
</script>

<template>
  <Replay :height="500" @replay="reset">
    <AskUserQuestions
      :questions="questions"
      v-model:current-index="index"
      v-model:answers="answers"
      @complete="index = 0"
    />
    <p style="margin: 0; font-size: 12px; color: var(--zx-muted-foreground)">{{ `Question ${index + 1} shown, ${answered} answered` }}</p>
  </Replay>
</template>
