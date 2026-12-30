import { AskUserQuestions, type AskUserAnswers, type AskUserQuestion } from "@zerx-ui/react";
import { useState } from "react";
import { Replay } from "./replay.ts";

const questions: AskUserQuestion[] = [
  { id: "theme", title: "Which theme do you prefer?", options: [{ id: "light", title: "Light" }, { id: "dark", title: "Dark" }] },
  { id: "density", title: "How dense should lists be?", options: [{ id: "default", title: "Comfortable" }, { id: "compact", title: "Compact" }] },
  { id: "start", title: "Where do you want to start?", options: [{ id: "blank", title: "Blank project" }, { id: "template", title: "Template" }] },
];

function Controlled() {
  const [index, setIndex] = useState(0);
  const [answers, setAnswers] = useState<AskUserAnswers>({});
  const answered = Object.values(answers).filter((answer) => !answer.skipped).length;

  return (
    <>
      <AskUserQuestions
        questions={questions}
        currentIndex={index}
        onCurrentIndexChange={setIndex}
        answers={answers}
        onAnswersChange={setAnswers}
        onComplete={() => setIndex(0)}
      />
      <p style={{ margin: 0, fontSize: 12, color: "var(--zx-muted-foreground)" }}>
        Question {index + 1} shown, {answered} answered
      </p>
    </>
  );
}

export default function ControlledDemo() {
  return (
    <Replay height={500}>
      <Controlled />
    </Replay>
  );
}
