import { InputMessage } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

const suggestions = [
  "Summarize the last release notes",
  "Draft a reply to the design review",
  "Explain how the spring tiers differ",
  "Plan the next sprint in five bullets",
];

export default function Suggestions() {
  const [value, setValue] = createSignal("");
  const [sent, setSent] = createSignal(["Make this composer feel lighter"]);

  return (
    <div
      style={{
        display: "flex",
        "flex-direction": "column",
        "justify-content": "flex-start",
        width: "100%",
        "max-width": "520px",
        height: "320px",
      }}
    >
      <InputMessage
        value={value()}
        onValueChange={setValue}
        placeholderSuggestion="What changed since yesterday?"
        suggestions={suggestions}
        history={sent()}
        onSend={(text) => {
          setSent([...sent(), text]);
          setValue("");
        }}
      />
    </div>
  );
}
