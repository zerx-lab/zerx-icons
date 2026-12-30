import { Button, DropdownContent, DropdownMenu, DropdownTrigger, MenuItem } from "@zerx-ui/solid";
import { createSignal, For } from "solid-js";

const columns = ["Name", "Status", "Owner", "Priority", "Updated"];

export default function MultipleSelection() {
  const [shown, setShown] = createSignal(["Name", "Status"]);
  const toggle = (column: string) =>
    setShown(shown().includes(column) ? shown().filter((other) => other !== column) : [...shown(), column]);

  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "308px" }}>
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">Columns</Button>
        </DropdownTrigger>
        <DropdownContent multiple>
          <For each={columns}>
            {(column) => (
              <MenuItem value={column} label={column} checked={shown().includes(column)} onSelect={() => toggle(column)} />
            )}
          </For>
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}
