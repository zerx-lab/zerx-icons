import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectSeparator,
  SelectTrigger,
} from "@zerx-ui/react";

export default function Groups() {
  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 308 }}>
      <Select>
        <SelectTrigger aria-label="Deployment region" placeholder="Choose a region" style={{ width: 220 }} />
        <SelectContent>
          <SelectGroup>
            <SelectLabel>Europe</SelectLabel>
            <SelectItem value="fra" label="Frankfurt" />
            <SelectItem value="lhr" label="London" />
            <SelectItem value="arn" label="Stockholm" />
          </SelectGroup>
          <SelectSeparator />
          <SelectGroup>
            <SelectLabel>Americas</SelectLabel>
            <SelectItem value="iad" label="Washington, D.C." />
            <SelectItem value="gru" label="São Paulo" />
          </SelectGroup>
        </SelectContent>
      </Select>
    </div>
  );
}
