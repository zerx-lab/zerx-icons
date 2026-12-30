import type { AskUserAnswers, AskUserQuestion, AskUserQuestionsSize } from "@zerx-ui/core/ask-user-questions";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const askUserQuestionsProps = {
  questions: { type: Array as PropType<readonly AskUserQuestion[]>, required: true as const },
  currentIndex: Number,
  defaultCurrentIndex: { type: Number, default: 0 },
  answers: Object as PropType<AskUserAnswers>,
  defaultAnswers: Object as PropType<AskUserAnswers>,
  skipLabel: { type: String, default: "Skip" },
  size: String as PropType<AskUserQuestionsSize>,
};

export type AskUserQuestionsProps = ExtractPublicPropTypes<typeof askUserQuestionsProps>;
