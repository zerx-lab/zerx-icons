<script lang="ts">
  import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/svelte";
  import Replay from "./Replay.svelte";

  const questions: AskUserQuestion[] = [
    {
      title: "Name your workspace",
      freeText: true,
      freeTextMultiline: false,
      freeTextPlaceholder: "Acme design",
    },
    {
      title: "What do you want to build?",
      freeText: true,
    },
    {
      title: "Anything else we should know?",
      freeText: true,
      skippable: false,
      nextLabel: "Finish",
    },
  ];
</script>

<Replay height={500}>
  <AskUserQuestions {questions} />
</Replay>
