import { Button } from "@zerx-ui/solid";

export default function Shortcut() {
  return (
    <div style={{ display: "flex", "flex-wrap": "wrap", gap: "8px" }}>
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
