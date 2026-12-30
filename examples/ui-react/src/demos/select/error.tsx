import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/react";
import { useState } from "react";

export default function ErrorState() {
  const [role, setRole] = useState("");

  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 268 }}>
      <Select value={role} onValueChange={setRole} required>
        <SelectTrigger
          aria-label="Role"
          placeholder="Select a role"
          error={role ? undefined : "Choose a role to continue."}
          style={{ width: 240 }}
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
