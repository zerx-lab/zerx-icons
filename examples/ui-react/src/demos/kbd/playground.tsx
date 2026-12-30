import { KbdGroup, type KbdTone } from "@zerx-ui/react";

interface Props {
  keys?: string;
  tone?: KbdTone;
}

export default function Playground({ keys = "mod+shift+p", tone = "default" }: Props) {
  return (
    // inverted 键帽要放在深色表面上才看得见。
    <div
      style={{
        display: "inline-flex",
        padding: 12,
        borderRadius: 8,
        background: tone === "inverted" ? "var(--zx-foreground)" : undefined,
      }}
    >
      <KbdGroup keys={keys} tone={tone} />
    </div>
  );
}
