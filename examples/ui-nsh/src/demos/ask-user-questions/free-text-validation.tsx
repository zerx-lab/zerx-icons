import { AskUserQuestions, type AskUserQuestion } from "zerx-ui-nsh";
import { Replay } from "./replay";

const questions: AskUserQuestion[] = [
  {
    title: "Where should we send the report?",
    freeText: true,
    freeTextMultiline: false,
    freeTextPlaceholder: "you@example.com",
    freeTextValidate: (value) => (/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(value) ? null : "Enter a valid email address."),
  },
];

export default function FreeTextValidation() {
  return <Replay height={500} content={() => <AskUserQuestions questions={questions} />} />;
}
