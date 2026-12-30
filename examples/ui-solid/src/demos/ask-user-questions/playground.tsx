import { AskUserQuestions, type AskUserQuestion } from "@zerx-ui/solid";
import { mergeProps } from "solid-js";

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

export default function Playground(input: Props) {
  const props = mergeProps(
    {
      type: "options" as const,
      layout: "inline" as const,
      chipPosition: "right" as const,
      multiSelect: false,
      allowOther: false,
      freeTextMultiline: true,
      count: "3" as const,
      skippable: true,
    },
    input,
  );
  const questions = (): AskUserQuestion[] =>
    content.slice(0, Number(props.count)).map(([title, options]) => ({
      title,
      options,
      layout: props.layout,
      chipPosition: props.chipPosition,
      multiSelect: props.multiSelect,
      allowOther: props.allowOther,
      freeText: props.type === "freeText",
      freeTextMultiline: props.freeTextMultiline,
      skippable: props.skippable,
    }));

  return (
    <div style={{ width: "100%", "max-width": "520px" }}>
      <AskUserQuestions questions={questions()} />
    </div>
  );
}
