import { ContextMenu, ContextMenuContent, ContextMenuTrigger, DropdownSeparator, MenuItem } from "@zerx-ui/react";
import { useRef, useState } from "react";

const files = ["brief.md", "budget.xlsx", "launch-plan.pdf", "logo.svg"];

const list = {
  width: 280,
  maxWidth: "100%",
  padding: 4,
  border: "1px solid var(--zx-border)",
  borderRadius: "var(--zx-radius-container)",
  fontSize: 13,
  userSelect: "none",
} as const;

const header = { padding: "6px 8px", color: "var(--zx-muted-foreground)" } as const;

export default function Filter() {
  /** 右键命中的行;菜单打开后才点亮。 */
  const hit = useRef("");
  const [file, setFile] = useState("");
  const [open, setOpen] = useState(false);

  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 348 }}>
      <ContextMenu onOpenChange={setOpen}>
        <ContextMenuTrigger
          style={list}
          filter={(target) => {
            const row = target.closest<HTMLElement>("[data-file]");
            hit.current = row?.dataset.file ?? "";
            return row !== null;
          }}
          onOpen={() => setFile(hit.current)}
        >
          <div style={header}>Only file rows open the menu</div>
          {files.map((name) => (
            <div
              key={name}
              data-file={name}
              tabIndex={0}
              style={{
                padding: "8px",
                borderRadius: "var(--zx-radius-item)",
                background: open && file === name ? "var(--zx-hover)" : undefined,
              }}
            >
              {name}
            </div>
          ))}
        </ContextMenuTrigger>
        <ContextMenuContent width={192}>
          <MenuItem value="open" label="Open" />
          <MenuItem value="rename" label="Rename" />
          <MenuItem value="duplicate" label="Duplicate" shortcut="mod+d" />
          <DropdownSeparator />
          <MenuItem value="delete" label="Delete" destructive />
        </ContextMenuContent>
      </ContextMenu>
    </div>
  );
}
