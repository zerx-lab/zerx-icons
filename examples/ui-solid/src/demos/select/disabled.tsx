import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/solid";

export default function Disabled() {
  return (
    <div
      style={{
        display: "flex",
        "flex-wrap": "wrap",
        "justify-content": "center",
        "align-items": "flex-start",
        gap: "16px",
        height: "248px",
      }}
    >
      <Select defaultValue="team" disabled>
        <SelectTrigger aria-label="Plan, locked" style={{ width: "180px" }} />
        <SelectContent>
          <SelectItem value="team" label="Team" />
        </SelectContent>
      </Select>
      <Select>
        <SelectTrigger aria-label="Plan" placeholder="Choose a plan" style={{ width: "180px" }} />
        <SelectContent>
          <SelectItem value="free" label="Free" />
          <SelectItem value="pro" label="Pro" />
          <SelectItem value="enterprise" label="Enterprise" disabled />
        </SelectContent>
      </Select>
    </div>
  );
}
