<!-- controlled 示例:题号与答案由外部持有。 -->
<script lang="ts">
  import { AskUserQuestions, type AskUserAnswers, type AskUserQuestion } from "@zerx-ui/svelte";

  const questions: AskUserQuestion[] = [
    { id: "theme", title: "Which theme do you prefer?", options: [{ id: "light", title: "Light" }, { id: "dark", title: "Dark" }] },
    { id: "density", title: "How dense should lists be?", options: [{ id: "default", title: "Comfortable" }, { id: "compact", title: "Compact" }] },
    { id: "start", title: "Where do you want to start?", options: [{ id: "blank", title: "Blank project" }, { id: "template", title: "Template" }] },
  ];

  let index = $state(0);
  let answers = $state.raw<AskUserAnswers>({});
  const answered = $derived(Object.values(answers).filter((answer) => !answer.skipped).length);
</script>

<AskUserQuestions {questions} bind:currentIndex={index} bind:answers onComplete={() => (index = 0)} />
<p style="margin: 0; font-size: 12px; color: var(--zx-muted-foreground)">
  Question {index + 1} shown, {answered} answered
</p>
