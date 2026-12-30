import { Badge } from "@zerx-ui/solid";
import { For } from "solid-js";

const runs = [
  ["green", "Passed"],
  ["blue", "Running"],
  ["gray", "Queued"],
  ["red", "Broken"],
] as const;

export default function Ghost() {
  return (
    <div
      style={{
        display: "flex",
        "flex-wrap": "wrap",
        "justify-content": "center",
        gap: "16px",
        color: "var(--zx-muted-foreground)",
      }}
    >
      <For each={runs}>
        {([color, label]) => (
          <Badge variant="ghost" color={color}>
            {label}
          </Badge>
        )}
      </For>
    </div>
  );
}
