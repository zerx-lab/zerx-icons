import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/solid";
import { Replay } from "./replay.ts";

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

export default function FreeText() {
  return (
    <Replay height={500}>
      <AskUserQuestions questions={questions} />
    </Replay>
  );
}
