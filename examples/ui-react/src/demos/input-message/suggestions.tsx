import { InputMessage } from "@zerx-ui/react";
import { useState } from "react";

const suggestions = [
  "Summarize the last release notes",
  "Draft a reply to the design review",
  "Explain how the spring tiers differ",
  "Plan the next sprint in five bullets",
];

export default function Suggestions() {
  const [value, setValue] = useState("");
  const [sent, setSent] = useState(["Make this composer feel lighter"]);

  return (
    <div style={{ display: "flex", flexDirection: "column", justifyContent: "flex-start", width: "100%", maxWidth: 520, height: 320 }}>
      <InputMessage
        value={value}
        onValueChange={setValue}
        placeholderSuggestion="What changed since yesterday?"
        suggestions={suggestions}
        history={sent}
        onSend={(text) => {
          setSent([...sent, text]);
          setValue("");
        }}
      />
    </div>
  );
}
