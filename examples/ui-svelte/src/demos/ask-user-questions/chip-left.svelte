<script lang="ts">
  import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/svelte";
  import Replay from "./Replay.svelte";

  const questions: AskUserQuestion[] = [
    {
      title: "Pick a plan",
      chipPosition: "left",
      options: [
        { title: "Free", description: "For side projects" },
        { title: "Team", description: "Shared workspaces" },
        { title: "Business", description: "Controls and audit" },
      ],
    },
    {
      title: "How should we bill you?",
      chipPosition: "left",
      layout: "stacked",
      options: [
        { title: "Monthly", description: "Cancel at any time, billed on the day you signed up." },
        { title: "Yearly", description: "Two months free, billed once with a single invoice." },
      ],
    },
    {
      title: "Which add-ons do you want?",
      chipPosition: "left",
      multiSelect: true,
      options: [
        { title: "Priority support" },
        { title: "Single sign-on" },
        { title: "Extra storage" },
      ],
    },
    {
      title: "How did you hear about us?",
      chipPosition: "left",
      allowOther: true,
      options: [
        { title: "A colleague" },
        { title: "Search" },
        { title: "A conference" },
      ],
    },
    {
      title: "Accept the terms?",
      chipPosition: "left",
      skippable: false,
      options: [
        { title: "I accept" },
        { title: "I need to read them first" },
      ],
    },
  ];
</script>

<Replay height={540}>
  <AskUserQuestions {questions} />
</Replay>
