import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/react";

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

export default function Playground({
  type = "options",
  layout = "inline",
  chipPosition = "right",
  multiSelect = false,
  allowOther = false,
  freeTextMultiline = true,
  count = "3",
  skippable = true,
}: Props) {
  const questions: AskUserQuestion[] = content.slice(0, Number(count)).map(([title, options]) => ({
    title,
    options,
    layout,
    chipPosition,
    multiSelect,
    allowOther,
    freeText: type === "freeText",
    freeTextMultiline,
    skippable,
  }));

  return (
    <div style={{ width: "100%", maxWidth: 520 }}>
      <AskUserQuestions questions={questions} />
    </div>
  );
}
