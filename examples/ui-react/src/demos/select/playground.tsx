import { Select, SelectContent, SelectItem, SelectTrigger, type SelectVariant } from "@zerx-ui/react";

interface Props {
  variant?: SelectVariant;
  icon?: boolean;
  error?: boolean;
  disabled?: boolean;
}

function Icon({ d }: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
      <path d={d} />
    </svg>
  );
}

const folder = <Icon d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />;

export default function Playground({ variant = "bordered", icon = false, error = false, disabled = false }: Props) {
  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 388 }}>
      <Select disabled={disabled}>
        <SelectTrigger
          variant={variant}
          aria-label="Project"
          placeholder="Choose a project"
          icon={icon && folder}
          error={error ? "Choose a project to continue." : undefined}
          style={{ width: 220 }}
        />
        <SelectContent>
          <SelectItem value="website" label="Website" icon={icon && folder} />
          <SelectItem value="mobile" label="Mobile app" icon={icon && folder} />
          <SelectItem value="api" label="Public API" icon={icon && folder} />
          <SelectItem value="docs" label="Documentation" icon={icon && folder} />
        </SelectContent>
      </Select>
    </div>
  );
}
