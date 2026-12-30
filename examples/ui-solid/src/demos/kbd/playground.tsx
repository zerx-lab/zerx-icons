import { KbdGroup, type KbdTone } from "@zerx-ui/solid";
import { mergeProps } from "solid-js";

interface Props {
  keys?: string;
  tone?: KbdTone;
}

export default function Playground(input: Props) {
  const props = mergeProps({ keys: "mod+shift+p", tone: "default" as const }, input);

  return (
    // inverted 键帽要放在深色表面上才看得见。
    <div
      style={{
        display: "inline-flex",
        padding: "12px",
        "border-radius": "8px",
        background: props.tone === "inverted" ? "var(--zx-foreground)" : undefined,
      }}
    >
      <KbdGroup keys={props.keys} tone={props.tone} />
    </div>
  );
}
