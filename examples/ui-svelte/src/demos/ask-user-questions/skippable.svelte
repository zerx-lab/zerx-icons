<script lang="ts">
  import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/svelte";
  import Replay from "./Replay.svelte";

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

<Replay height={500}>
  <AskUserQuestions {questions} />
</Replay>
