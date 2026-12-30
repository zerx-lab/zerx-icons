<script setup lang="ts">
import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/vue";
import { Replay } from "./replay.ts";

const questions: AskUserQuestion[] = [
  {
    title: "How long have you used the app?",
    options: [
      { title: "Less than a week" },
      { title: "A few months" },
      { title: "More than a year" },
    ],
  },
  {
    title: "How often do you open it?",
    options: [
      { title: "Every day" },
      { title: "A few times a week" },
      { title: "Rarely" },
    ],
  },
  {
    title: "Would you recommend it?",
    options: [
      { title: "Yes, already have" },
      { title: "Probably" },
      { title: "Not yet" },
    ],
  },
];
</script>

<template>
  <Replay :height="500">
    <AskUserQuestions :questions="questions" />
  </Replay>
</template>
