import { Badge } from "@zerx-ui/solid";
import { For } from "solid-js";
import { badges } from "./solid.tsx";

export default function Dot() {
  return (
    <div style={{ display: "flex", "flex-wrap": "wrap", "justify-content": "center", gap: "8px" }}>
      <For each={badges}>
        {([color, label]) => (
          <Badge variant="dot" color={color}>
            {label}
          </Badge>
        )}
      </For>
    </div>
  );
}
