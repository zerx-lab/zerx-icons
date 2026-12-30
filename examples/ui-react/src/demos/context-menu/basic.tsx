import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuTrigger,
  DropdownSeparator,
  DropdownSub,
  DropdownSubContent,
  DropdownSubTrigger,
  MenuItem,
} from "@zerx-ui/react";
import { useState } from "react";

const area = {
  display: "grid",
  placeItems: "center",
  width: 320,
  maxWidth: "100%",
  height: 180,
  border: "1px dashed var(--zx-border)",
  borderRadius: "var(--zx-radius-container)",
  color: "var(--zx-muted-foreground)",
  fontSize: 13,
  userSelect: "none",
} as const;

export default function Basic() {
  const [bookmarks, setBookmarks] = useState(true);

  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 408 }}>
      <ContextMenu>
        <ContextMenuTrigger style={area}>Right-click here</ContextMenuTrigger>
        <ContextMenuContent width={224}>
          <MenuItem value="back" label="Back" shortcut="mod+[" />
          <MenuItem value="forward" label="Forward" shortcut="mod+]" disabled />
          <MenuItem value="reload" label="Reload" shortcut="mod+r" />
          <DropdownSub>
            <DropdownSubTrigger value="more" label="More tools" />
            <DropdownSubContent>
              <MenuItem value="save" label="Save page as…" />
              <MenuItem value="shortcut" label="Create shortcut…" />
              <MenuItem value="devtools" label="Developer tools" />
            </DropdownSubContent>
          </DropdownSub>
          <DropdownSeparator />
          <MenuItem
            value="bookmarks"
            label="Show bookmarks"
            checked={bookmarks}
            onSelect={() => setBookmarks(!bookmarks)}
          />
        </ContextMenuContent>
      </ContextMenu>
    </div>
  );
}
