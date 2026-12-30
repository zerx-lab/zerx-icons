import { signal, View } from "nsh";
import { Button, InputMessage, InputMessageAttach, type ThumbnailFile } from "zerx-ui-nsh";
import { brief, photo } from "./sample-files";

interface Props {
  suggestion?: boolean;
  suggestions?: boolean;
  history?: boolean;
  attachments?: boolean;
  minRows?: number;
  maxRows?: number;
  placeholder?: string;
  disabled?: boolean;
  leftSlot?: boolean;
  rightSlot?: boolean;
  status?: "off" | "idle" | "streaming";
}

const SUGGESTIONS = [
  "Summarize the last release notes",
  "Draft a reply to the design review",
  "Explain how the spring tiers differ",
  "Plan the next sprint in five bullets",
];
const HISTORY = ["Make this composer feel lighter"];

function Composer(props: { options: Props }) {
  const value = signal("");
  const files = signal<ThumbnailFile[]>(props.options.attachments ? [photo, brief] : []);
  const sent = signal(HISTORY);
  const status = () => {
    const current = props.options.status ?? "off";
    return current === "off" ? undefined : current;
  };

  return (
    <InputMessage
      value={value()}
      onValueChange={(event) => value.set(event.value)}
      files={files()}
      onFilesChange={(event) => files.set(event.files)}
      defaultQueue={[]}
      status={status()}
      onStop={() => {}}
      minRows={props.options.minRows ?? 1}
      maxRows={props.options.maxRows ?? 8}
      placeholder={props.options.placeholder ?? "Ask anything…"}
      disabled={props.options.disabled ?? false}
      placeholderSuggestion={(props.options.suggestion ?? true) ? "What changed since yesterday?" : undefined}
      suggestions={(props.options.suggestions ?? true) ? SUGGESTIONS : []}
      history={(props.options.history ?? true) ? sent() : []}
      leftSlot={(props.options.leftSlot ?? true) ? <InputMessageAttach /> : undefined}
      rightSlot={
        (props.options.rightSlot ?? false) ? (
          <Button variant="ghost" size="compact">
            Balanced
          </Button>
        ) : undefined
      }
      onSend={(message) => {
        if (message.value) sent.set([...sent(), message.value]);
        value.set("");
        files.set([]);
      }}
    />
  );
}

export default function Playground(props: Props) {
  return (
    <View class="w-full max-w-[520px]">
      {/* 预置附件只在挂载时生效,切换开关要重建。 */}
      <Each of={[String(props.attachments)]}>{() => <Composer options={props} />}</Each>
    </View>
  );
}
