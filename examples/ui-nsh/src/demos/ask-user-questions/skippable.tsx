import { AskUserQuestions, type AskUserQuestion } from "zerx-ui-nsh";
import { Replay } from "./replay";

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

export default function Skippable() {
  return <Replay height={500} content={() => <AskUserQuestions questions={questions} />} />;
}
