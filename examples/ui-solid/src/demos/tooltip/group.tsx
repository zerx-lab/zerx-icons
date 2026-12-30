import { Button, Tooltip, TooltipGroup } from "@zerx-ui/solid";
import { For } from "solid-js";

const tools = [
  ["Copy", "M9 9h11v11H9zM5 15H4V4h11v1"],
  ["Edit", "M5 15L15.5 4.5a2.1 2.1 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3"],
  ["Search", "M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0zM15.2 15.2L20 20"],
  ["Delete", "M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14"],
] as const;

export default function Group() {
  return (
    <TooltipGroup>
      <div style={{ display: "flex", gap: "4px" }}>
        <For each={tools}>
          {([label, path]) => (
            <Tooltip content={label}>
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
