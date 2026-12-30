import { View } from "nsh";
import { Icon, Select, SelectContent, SelectItem, SelectTrigger } from "zerx-ui-nsh";

interface Props {
  variant?: "bordered" | "borderless";
  icon?: boolean;
  error?: boolean;
  disabled?: boolean;
}

const folder = "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z";

const projects = [
  ["website", "Website"],
  ["mobile", "Mobile app"],
  ["api", "Public API"],
  ["docs", "Documentation"],
] as const;

export default function Playground(props: Props) {
  return (
    <View class="flex-1 items-center">
      <Select disabled={props.disabled ?? false}>
        <SelectTrigger
          variant={props.variant ?? "bordered"}
          ariaLabel="Project"
          placeholder="Choose a project"
          icon={props.icon ? <Icon d={folder} /> : undefined}
          error={props.error ? "Choose a project to continue." : ""}
          style={{ width: 220 }}
        />
        <SelectContent>
          {projects.map(([value, label]) => (
            <SelectItem value={value} label={label} icon={props.icon ? folder : ""} />
          ))}
        </SelectContent>
      </Select>
    </View>
  );
}
