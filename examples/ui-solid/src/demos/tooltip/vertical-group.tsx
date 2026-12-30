import { Button, Tooltip, TooltipGroup } from "@zerx-ui/solid";
import { For } from "solid-js";

const tools = [
  ["Select", "M6 3l12 9-6 1-3 6z"],
  ["Draw", "M5 15L15.5 4.5a2.1 2.1 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3"],
  ["Rectangle", "M5 5h14v14H5z"],
  ["Ellipse", "M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0z"],
] as const;

export default function VerticalGroup() {
  return (
    <TooltipGroup>
      <div style={{ display: "inline-flex", "flex-direction": "column", gap: "4px" }}>
        <For each={tools}>
          {([label, path]) => (
            <Tooltip content={label} side="right">
              <Button variant="ghost" size="icon" label={label}>
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                  <path d={path} />
                </svg>
              </Button>
            </Tooltip>
          )}
        </For>
      </div>
    </TooltipGroup>
  );
}
