import { KbdGroup } from "@zerx-ui/react";

export default function Combo() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", gap: 16 }}>
      <KbdGroup keys="mod+k" />
      <KbdGroup keys="mod+shift+p" />
      <KbdGroup keys="alt+↑" />
      <KbdGroup keys={["Page Up"]} />
    </div>
  );
}
