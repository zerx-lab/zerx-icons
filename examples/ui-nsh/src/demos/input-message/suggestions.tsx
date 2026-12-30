import { signal, View } from "nsh";
import { InputMessage } from "zerx-ui-nsh";

const suggestions = [
  "Summarize the last release notes",
  "Draft a reply to the design review",
  "Explain how the spring tiers differ",
  "Plan the next sprint in five bullets",
];

export default function Suggestions() {
  const value = signal("");
  const sent = signal(["Make this composer feel lighter"]);

  return (
    <View class="w-full max-w-[520px] justify-start" style={{ height: 320 }}>
      <InputMessage
        value={value()}
        onValueChange={(event) => value.set(event.value)}
        placeholderSuggestion="What changed since yesterday?"
        suggestions={suggestions}
        history={sent()}
        onSend={(message) => {
          sent.set([...sent(), message.value]);
          value.set("");
        }}
      />
    </View>
  );
}
