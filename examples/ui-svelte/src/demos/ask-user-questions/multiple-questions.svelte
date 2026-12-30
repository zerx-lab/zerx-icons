<script lang="ts">
  import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/svelte";
  import Replay from "./Replay.svelte";

  const questions: AskUserQuestion[] = [
    {
      title: "What is your role?",
      options: [
        { title: "Designer", description: "Interfaces and flows" },
        { title: "Engineer", description: "Code and systems" },
        { title: "Product manager", description: "Scope and priorities" },
        { title: "Founder", description: "A bit of everything" },
      ],
    },
    {
      title: "Which tool do you use most?",
      options: [
        { title: "Design canvas", description: "Layouts and prototypes" },
        { title: "Code editor", description: "Components and logic" },
        { title: "Issue tracker", description: "Plans and status" },
        { title: "Documents", description: "Specs and notes" },
      ],
    },
    {
      title: "How big is your team?",
      options: [
        { title: "Just me", description: "Working solo" },
        { title: "2 to 5", description: "A small group" },
        { title: "6 to 20", description: "A few squads" },
        { title: "More than 20", description: "Several teams" },
      ],
    },
    {
      title: "How long have you been doing this?",
      options: [
        { title: "Under a year", description: "Still learning the ropes" },
        { title: "1 to 3 years", description: "Finding a rhythm" },
        { title: "4 to 10 years", description: "Well practiced" },
        { title: "Over 10 years", description: "Seen a few cycles" },
      ],
    },
  ];
</script>

<Replay height={500}>
  <AskUserQuestions {questions} />
</Replay>
