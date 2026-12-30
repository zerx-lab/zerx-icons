import { Button } from "@zerx-ui/react";

export default function Shortcut() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", gap: 8 }}>
      <Button shortcut="⌘↵">Insert</Button>
      <Button variant="secondary" shortcut="⌘K">
        Find
      </Button>
      <Button variant="tertiary" shortcut={["Ctrl", "S"]}>
        Save
      </Button>
    </div>
  );
}
