<script lang="ts">
  import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/svelte";
  import Replay from "./Replay.svelte";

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

<Replay height={500}>
  <AskUserQuestions {questions} />
</Replay>
