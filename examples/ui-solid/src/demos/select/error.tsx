import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

export default function ErrorState() {
  const [role, setRole] = createSignal("");

  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "268px" }}>
      <Select value={role()} onValueChange={setRole} required>
        <SelectTrigger
          aria-label="Role"
          placeholder="Select a role"
          error={role() ? undefined : "Choose a role to continue."}
          style={{ width: "240px" }}
        />
        <SelectContent>
          <SelectItem value="admin" label="Administrator" />
          <SelectItem value="editor" label="Editor" />
          <SelectItem value="viewer" label="Viewer" />
        </SelectContent>
      </Select>
    </div>
  );
}
