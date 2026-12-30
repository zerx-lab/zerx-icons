import { signal, View } from "nsh";
import { AskUserQuestions, Typography, type AskUserAnswer, type AskUserQuestion } from "zerx-ui-nsh";
import { Replay } from "./replay";

const questions: AskUserQuestion[] = [
  { id: "theme", title: "Which theme do you prefer?", options: [{ id: "light", title: "Light" }, { id: "dark", title: "Dark" }] },
  { id: "density", title: "How dense should lists be?", options: [{ id: "default", title: "Comfortable" }, { id: "compact", title: "Compact" }] },
  { id: "start", title: "Where do you want to start?", options: [{ id: "blank", title: "Blank project" }, { id: "template", title: "Template" }] },
];

function Held() {
  const index = signal(0);
  const answers = signal<Record<string, AskUserAnswer>>({});
  const answered = () => Object.values(answers()).filter((answer) => !answer.skipped).length;

  return (
    <View class="w-full gap-3">
      <AskUserQuestions
        questions={questions}
        currentIndex={index()}
        onCurrentIndexChange={(event) => index.set(event.index)}
        answers={answers()}
        onAnswersChange={(event) => answers.set(event.answers)}
        onComplete={() => index.set(0)}
      />
      <Typography variant="caption" muted text={`Question ${index() + 1} shown, ${answered()} answered`} />
    </View>
  );
}

export default function Controlled() {
  return <Replay height={500} content={() => <Held />} />;
}
