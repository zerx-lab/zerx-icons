import { Badge } from "@zerx-ui/solid";
import { For } from "solid-js";

export const badges = [
  ["violet", "Design"],
  ["amber", "Research"],
  ["green", "Stable"],
  ["blue", "Docs"],
  ["rose", "Urgent"],
] as const;

export default function Solid() {
  return (
    <div style={{ display: "flex", "flex-wrap": "wrap", "justify-content": "center", gap: "8px" }}>
      <For each={badges}>{([color, label]) => <Badge color={color}>{label}</Badge>}</For>
    </div>
  );
}
