import { Button, Tooltip } from "@zerx-ui/solid";
import { For } from "solid-js";

const sides = [
  ["top", "Top"],
  ["right", "Right"],
  ["bottom", "Bottom"],
  ["left", "Left"],
] as const;

export default function Placement() {
  return (
    <div style={{ display: "flex", "flex-wrap": "wrap", gap: "8px" }}>
      <For each={sides}>
        {([side, label]) => (
          <Tooltip side={side} content={`On the ${side}`}>
            <Button variant="tertiary">{label}</Button>
          </Tooltip>
        )}
      </For>
    </div>
  );
}
