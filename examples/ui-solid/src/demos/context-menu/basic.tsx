import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuTrigger,
  DropdownSeparator,
  DropdownSub,
  DropdownSubContent,
  DropdownSubTrigger,
  MenuItem,
} from "@zerx-ui/solid";
import { createSignal } from "solid-js";

const area = {
  display: "grid",
  "place-items": "center",
  width: "320px",
  "max-width": "100%",
  height: "180px",
  border: "1px dashed var(--zx-border)",
  "border-radius": "var(--zx-radius-container)",
  color: "var(--zx-muted-foreground)",
  "font-size": "13px",
  "user-select": "none",
} as const;

export default function Basic() {
  const [bookmarks, setBookmarks] = createSignal(true);

  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "408px" }}>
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
            checked={bookmarks()}
            onSelect={() => setBookmarks(!bookmarks())}
          />
        </ContextMenuContent>
      </ContextMenu>
    </div>
  );
}
