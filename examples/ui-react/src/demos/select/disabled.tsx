import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/react";

export default function Disabled() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "center", alignItems: "flex-start", gap: 16, height: 248 }}>
      <Select defaultValue="team" disabled>
        <SelectTrigger aria-label="Plan, locked" style={{ width: 180 }} />
        <SelectContent>
          <SelectItem value="team" label="Team" />
        </SelectContent>
      </Select>
      <Select>
        <SelectTrigger aria-label="Plan" placeholder="Choose a plan" style={{ width: 180 }} />
        <SelectContent>
          <SelectItem value="free" label="Free" />
          <SelectItem value="pro" label="Pro" />
          <SelectItem value="enterprise" label="Enterprise" disabled />
        </SelectContent>
      </Select>
    </div>
  );
}
