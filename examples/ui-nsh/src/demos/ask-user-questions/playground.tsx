import { View } from "nsh";
import { AskUserQuestions, type AskUserQuestion } from "zerx-ui-nsh";

interface Props {
  type?: "options" | "freeText";
  layout?: "inline" | "stacked";
  chipPosition?: "right" | "left";
  multiSelect?: boolean;
  allowOther?: boolean;
  freeTextMultiline?: boolean;
  count?: "1" | "2" | "3";
  skippable?: boolean;
}

const content = [
  [
    "What should we focus on next?",
    [
      { title: "Performance", description: "Faster loads" },
      { title: "Accessibility", description: "Keyboard and screen readers" },
      { title: "Polish", description: "Small rough edges" },
    ],
  ],
  [
    "Who is it for?",
    [
      { title: "New users", description: "First run" },
      { title: "Daily users", description: "Speed matters" },
      { title: "Admins", description: "Control and audit" },
    ],
  ],
  [
    "When do you need it?",
    [
      { title: "This week", description: "Urgent" },
      { title: "This month", description: "Planned" },
      { title: "No rush", description: "Whenever it is ready" },
    ],
  ],
] as const;

export default function Playground(props: Props) {
  const questions = (): AskUserQuestion[] =>
    content.slice(0, Number(props.count ?? "3")).map(([title, options]) => ({
      title,
      options: [...options],
      layout: props.layout ?? "inline",
      chipPosition: props.chipPosition ?? "right",
      multiSelect: props.multiSelect ?? false,
      allowOther: props.allowOther ?? false,
      freeText: props.type === "freeText",
      freeTextMultiline: props.freeTextMultiline ?? true,
      skippable: props.skippable ?? true,
    }));

  return (
    <View class="w-full max-w-[520px]">
      <AskUserQuestions questions={questions()} />
    </View>
  );
}
