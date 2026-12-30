import { Button, DropdownContent, DropdownMenu, DropdownTrigger, MenuItem } from "@zerx-ui/react";
import { useState } from "react";

const columns = ["Name", "Status", "Owner", "Priority", "Updated"];

export default function MultipleSelection() {
  const [shown, setShown] = useState(["Name", "Status"]);

  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 308 }}>
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">Columns</Button>
        </DropdownTrigger>
        <DropdownContent multiple>
          {columns.map((column) => (
            <MenuItem
              key={column}
              value={column}
              label={column}
              checked={shown.includes(column)}
              onSelect={() =>
                setShown(shown.includes(column) ? shown.filter((other) => other !== column) : [...shown, column])
              }
            />
          ))}
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}
