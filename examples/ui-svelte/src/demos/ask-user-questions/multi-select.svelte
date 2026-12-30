<script lang="ts">
  import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/svelte";
  import Replay from "./Replay.svelte";

  const questions: AskUserQuestion[] = [
    {
      title: "Which features matter most?",
      multiSelect: true,
      nextLabel: "Continue",
      options: [
        { title: "Dark mode", description: "Follows the system" },
        { title: "Keyboard shortcuts", description: "Every action reachable" },
        { title: "Offline support", description: "Works without a network" },
        { title: "Sharing", description: "Invite by link" },
      ],
    },
    {
      title: "Which platforms should it run on?",
      multiSelect: true,
      options: [
        { title: "Web", description: "Any modern browser" },
        { title: "macOS", description: "Native window" },
        { title: "Windows", description: "Native window" },
        { title: "Mobile", description: "iOS and Android" },
      ],
    },
    {
      title: "Which integrations do you need?",
      multiSelect: true,
      options: [
        { title: "Chat", description: "Post updates to a channel" },
        { title: "Calendar", description: "Sync due dates" },
        { title: "Source control", description: "Link commits to tasks" },
        { title: "Cloud storage", description: "Attach files" },
        { title: "Email", description: "Daily digest" },
      ],
    },
  ];
</script>

<Replay height={500}>
  <AskUserQuestions {questions} />
</Replay>
