import { Button, InputMessage, InputMessageAttach } from "@zerx-ui/solid";
import { createSignal, mergeProps, Show } from "solid-js";
import { brief, photo } from "./sample-files.ts";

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

function Composer(input: Props) {
  const props = mergeProps(
    {
      suggestion: true,
      suggestions: true,
      history: true,
      attachments: false,
      minRows: 1,
      maxRows: 8,
      placeholder: "Ask anything…",
      disabled: false,
      leftSlot: true,
      rightSlot: false,
      status: "off" as const,
    },
    input,
  );
  const [value, setValue] = createSignal("");
  const [files, setFiles] = createSignal(props.attachments ? [photo, brief] : []);
  const [sent, setSent] = createSignal(HISTORY);

  return (
    <InputMessage
      value={value()}
      onValueChange={setValue}
      files={files()}
      onFilesChange={setFiles}
      defaultQueue={[]}
      status={props.status === "off" ? undefined : props.status}
      onStop={props.status === "off" ? undefined : () => {}}
      minRows={props.minRows}
      maxRows={props.maxRows}
      placeholder={props.placeholder}
      disabled={props.disabled}
      placeholderSuggestion={props.suggestion ? "What changed since yesterday?" : undefined}
      suggestions={props.suggestions ? SUGGESTIONS : undefined}
      history={props.history ? sent() : undefined}
      leftSlot={props.leftSlot ? <InputMessageAttach /> : undefined}
      rightSlot={
        props.rightSlot ? (
          <Button variant="ghost" size="compact">
            Balanced
          </Button>
        ) : undefined
      }
      onSend={(text) => {
        if (text) setSent([...sent(), text]);
        setValue("");
        setFiles([]);
      }}
    />
  );
}

export default function Playground(props: Props) {
  return (
    <div style={{ width: "100%", "max-width": "520px" }}>
      {/* 预置附件只在挂载时生效,切换开关要重建。 */}
      <Show when={String(props.attachments)} keyed>
        {(_key) => <Composer {...props} />}
      </Show>
    </div>
  );
}
