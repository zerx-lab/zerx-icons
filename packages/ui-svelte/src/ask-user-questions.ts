import type { AskUserAnswers, AskUserQuestion, AskUserQuestionsSize } from "@zerx-ui/core/ask-user-questions";
import type { HTMLAttributes } from "svelte/elements";

export { default as AskUserQuestions } from "./AskUserQuestions.svelte";
export type {
  AskUserAnswer,
  AskUserAnswers,
  AskUserOption,
  AskUserQuestion,
  AskUserQuestionsSize,
} from "@zerx-ui/core/ask-user-questions";

export type AskUserQuestionsProps = Omit<HTMLAttributes<HTMLDivElement>, "children" | "onsubmit"> & {
  questions: readonly AskUserQuestion[];
  currentIndex?: number;
  defaultCurrentIndex?: number;
  onCurrentIndexChange?: (index: number) => void;
  answers?: AskUserAnswers;
  defaultAnswers?: AskUserAnswers;
  onAnswersChange?: (answers: AskUserAnswers) => void;
  onComplete?: (answers: AskUserAnswers) => void;
  onSkip?: (questionId: string, index: number) => void;
  skipLabel?: string;
  size?: AskUserQuestionsSize;
  ref?: HTMLDivElement | null;
};
