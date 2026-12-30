import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/react";
import { Replay } from "./replay.ts";

const questions: AskUserQuestion[] = [
  {
    title: "What is blocking you right now?",
    allowOther: true,
    options: [
      { title: "Unclear requirements" },
      { title: "Waiting on review" },
      { title: "Flaky tests" },
    ],
  },
  {
    title: "What should improve first?",
    allowOther: true,
    options: [
      { title: "Build speed" },
      { title: "Documentation" },
      { title: "Release process" },
    ],
  },
  {
    title: "What would make this week easier?",
    allowOther: true,
    otherPlaceholder: "Anything else?",
    options: [
      { title: "Fewer meetings" },
      { title: "A clearer plan" },
      { title: "Another pair of hands" },
    ],
  },
];

export default function WithOther() {
  return (
    <Replay height={500}>
      <AskUserQuestions questions={questions} />
    </Replay>
  );
}
