import { signal, View } from "nsh";
import { Select, SelectContent, SelectItem, SelectTrigger } from "zerx-ui-nsh";

export default function ErrorState() {
  const role = signal("");

  return (
    <View class="flex-1 items-center">
      <Select value={role()} onValueChange={(event) => role.set(event.value)}>
        <SelectTrigger
          ariaLabel="Role"
          placeholder="Select a role"
          error={role() ? "" : "Choose a role to continue."}
          style={{ width: 240 }}
        />
        <SelectContent>
          <SelectItem value="admin" label="Administrator" />
          <SelectItem value="editor" label="Editor" />
          <SelectItem value="viewer" label="Viewer" />
        </SelectContent>
      </Select>
    </View>
  );
}
