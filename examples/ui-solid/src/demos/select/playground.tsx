import { Select, SelectContent, SelectItem, SelectTrigger, type SelectVariant } from "@zerx-ui/solid";

interface Props {
  variant?: SelectVariant;
  icon?: boolean;
  error?: boolean;
  disabled?: boolean;
}

function Icon(props: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
      <path d={props.d} />
    </svg>
  );
}

const folder = () => <Icon d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />;

export default function Playground(props: Props) {
  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "388px" }}>
      <Select disabled={props.disabled ?? false}>
        <SelectTrigger
          variant={props.variant ?? "bordered"}
          aria-label="Project"
          placeholder="Choose a project"
          icon={props.icon && folder()}
          error={props.error ? "Choose a project to continue." : undefined}
          style={{ width: "220px" }}
        />
        <SelectContent>
          <SelectItem value="website" label="Website" icon={props.icon && folder()} />
          <SelectItem value="mobile" label="Mobile app" icon={props.icon && folder()} />
          <SelectItem value="api" label="Public API" icon={props.icon && folder()} />
          <SelectItem value="docs" label="Documentation" icon={props.icon && folder()} />
        </SelectContent>
      </Select>
    </div>
  );
}
