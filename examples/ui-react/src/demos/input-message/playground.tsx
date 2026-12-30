import { Button, InputMessage, InputMessageAttach } from "@zerx-ui/react";
import { useState } from "react";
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

function Composer({
  suggestion = true,
  suggestions = true,
  history = true,
  attachments = false,
  minRows = 1,
  maxRows = 8,
  placeholder = "Ask anything…",
  disabled = false,
  leftSlot = true,
  rightSlot = false,
  status = "off",
}: Props) {
  const [value, setValue] = useState("");
  const [files, setFiles] = useState(attachments ? [photo, brief] : []);
  const [sent, setSent] = useState(HISTORY);

  return (
    <InputMessage
      value={value}
      onValueChange={setValue}
      files={files}
      onFilesChange={setFiles}
      defaultQueue={[]}
      status={status === "off" ? undefined : status}
      onStop={status === "off" ? undefined : () => {}}
      minRows={minRows}
      maxRows={maxRows}
      placeholder={placeholder}
      disabled={disabled}
      placeholderSuggestion={suggestion ? "What changed since yesterday?" : undefined}
      suggestions={suggestions ? SUGGESTIONS : undefined}
      history={history ? sent : undefined}
      leftSlot={leftSlot ? <InputMessageAttach /> : undefined}
      rightSlot={
        rightSlot ? (
          <Button variant="ghost" size="compact">
            Balanced
          </Button>
        ) : undefined
      }
      onSend={(text) => {
        if (text) setSent([...sent, text]);
        setValue("");
        setFiles([]);
      }}
    />
  );
}

export default function Playground(props: Props) {
  return (
    <div style={{ width: "100%", maxWidth: 520 }}>
      {/* 预置附件只在挂载时生效,切换开关要重建。 */}
      <Composer key={String(props.attachments)} {...props} />
    </div>
  );
}
