import { ContextMenu, ContextMenuContent, ContextMenuTrigger, DropdownSeparator, MenuItem } from "@zerx-ui/solid";
import { createSignal, For } from "solid-js";

const files = ["brief.md", "budget.xlsx", "launch-plan.pdf", "logo.svg"];

const list = {
  width: "280px",
  "max-width": "100%",
  padding: "4px",
  border: "1px solid var(--zx-border)",
  "border-radius": "var(--zx-radius-container)",
  "font-size": "13px",
  "user-select": "none",
} as const;

const header = { padding: "6px 8px", color: "var(--zx-muted-foreground)" } as const;

export default function Filter() {
  /** 右键命中的行;菜单打开后才点亮。 */
  let hit = "";
  const [file, setFile] = createSignal("");
  const [open, setOpen] = createSignal(false);

  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "348px" }}>
      <ContextMenu onOpenChange={setOpen}>
        <ContextMenuTrigger
          style={list}
          filter={(target) => {
            const row = target.closest<HTMLElement>("[data-file]");
            hit = row?.dataset.file ?? "";
            return row !== null;
          }}
          onOpen={() => setFile(hit)}
        >
          <div style={header}>Only file rows open the menu</div>
          <For each={files}>
            {(name) => (
              <div
                data-file={name}
                tabindex={0}
                style={{
                  padding: "8px",
                  "border-radius": "var(--zx-radius-item)",
                  background: open() && file() === name ? "var(--zx-hover)" : undefined,
                }}
              >
                {name}
              </div>
            )}
          </For>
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
