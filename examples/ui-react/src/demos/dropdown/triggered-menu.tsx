import {
  Button,
  DropdownContent,
  DropdownMenu,
  DropdownSeparator,
  DropdownTrigger,
  MenuItem,
} from "@zerx-ui/react";

export default function TriggeredMenu() {
  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 288 }}>
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">Options</Button>
        </DropdownTrigger>
        <DropdownContent>
          <MenuItem value="edit" label="Edit" shortcut="mod+e" />
          <MenuItem value="duplicate" label="Duplicate" shortcut="mod+d" />
          <MenuItem value="archive" label="Archive" />
          <MenuItem value="move" label="Move" disabled />
          <DropdownSeparator />
          <MenuItem value="delete" label="Delete" destructive />
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}
