import { ContextMenu, ContextMenuContent, ContextMenuTrigger, DropdownSeparator, MenuItem } from "@zerx-ui/react";

interface Props {
  disabled?: boolean;
}

export default function Playground({ disabled = false }: Props) {
  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 408 }}>
      <ContextMenu disabled={disabled}>
        <ContextMenuTrigger
          style={{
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
          }}
        >
          Right-click here
        </ContextMenuTrigger>
        <ContextMenuContent width={224}>
          <MenuItem value="cut" label="Cut" shortcut="mod+x" />
          <MenuItem value="copy" label="Copy" shortcut="mod+c" />
          <MenuItem value="paste" label="Paste" shortcut="mod+v" />
          <DropdownSeparator />
          <MenuItem value="delete" label="Delete" destructive />
        </ContextMenuContent>
      </ContextMenu>
    </div>
  );
}
