<script setup lang="ts">
import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/vue";
import { Replay } from "./replay.ts";

const questions: AskUserQuestion[] = [
  {
    title: "Where should we send the report?",
    freeText: true,
    freeTextMultiline: false,
    freeTextPlaceholder: "you@example.com",
    freeTextValidate: (value) => (/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(value) ? null : "Enter a valid email address."),
  },
];
</script>

<template>
  <Replay :height="500">
    <AskUserQuestions :questions="questions" />
  </Replay>
</template>
