<script lang="ts">
  import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/svelte";
  import Replay from "./Replay.svelte";

  const questions: AskUserQuestion[] = [
    {
      title: "Where should new tasks go?",
      layout: "stacked",
      options: [
        { title: "Inbox", description: "Everything lands in one place and you sort it into projects when you have a quiet moment." },
        { title: "Current project", description: "Tasks join whatever you are looking at, so capturing never pulls you out of context." },
        { title: "Ask every time", description: "A small picker appears on save." },
      ],
    },
    {
      title: "When should we notify you?",
      layout: "stacked",
      multiSelect: true,
      options: [
        { title: "Mentions", description: "Someone writes your name in a comment or a description." },
        { title: "Assignments", description: "A task is given to you or taken away." },
        { title: "Due dates", description: "The morning a task is due, in your time zone." },
      ],
    },
    {
      title: "Which view opens first?",
      layout: "stacked",
      allowOther: true,
      options: [
        { title: "List", description: "Dense rows, good for triage." },
        { title: "Board", description: "Columns by status, good for planning." },
      ],
    },
    {
      title: "Ready to create the workspace?",
      layout: "stacked",
      multiSelect: true,
      nextLabel: "Create workspace",
      skippable: false,
      options: [
        { title: "Create it", description: "You can change every answer later in settings." },
        { title: "Not yet", description: "Keep the draft and come back to it." },
      ],
    },
  ];
</script>

<Replay height={580}>
  <AskUserQuestions {questions} />
</Replay>
