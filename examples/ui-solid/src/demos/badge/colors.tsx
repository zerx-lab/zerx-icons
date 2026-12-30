import { Badge, badgeColors } from "@zerx-ui/solid";
import { For } from "solid-js";

export default function Colors() {
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "12px", width: "100%", "max-width": "560px" }}>
      <For each={["solid", "dot"] as const}>
        {(variant) => (
          <div style={{ display: "flex", "flex-wrap": "wrap", "justify-content": "center", gap: "8px" }}>
            <For each={badgeColors}>
              {(color) => (
                <Badge variant={variant} color={color}>
                  {color.charAt(0).toUpperCase() + color.slice(1)}
                </Badge>
              )}
            </For>
          </div>
        )}
      </For>
    </div>
  );
}
