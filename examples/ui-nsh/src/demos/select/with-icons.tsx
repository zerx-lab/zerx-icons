import { View } from "nsh";
import { Icon, Select, SelectContent, SelectItem, SelectTrigger } from "zerx-ui-nsh";

const bell = "M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15zM10 21h4";
const mail = "M4 6h16v12H4zM4 7l8 6 8-6";
const phone = "M8 3h8v18H8zM11 18h2";
const mute = "M5 5l14 14M6 16V11a6 6 0 0 1 9-5.2M18 11v4M10 21h4";

export default function WithIcons() {
  return (
    <View class="flex-1 items-center">
      <Select>
        <SelectTrigger
          ariaLabel="Notification channel"
          icon={<Icon d={bell} />}
          placeholder="Notify me by"
          style={{ width: 200 }}
        />
        <SelectContent>
          <SelectItem value="email" label="Email" icon={mail} />
          <SelectItem value="push" label="Push" icon={phone} />
          <SelectItem value="app" label="In app" icon={bell} />
          <SelectItem value="none" label="Nothing" icon={mute} />
        </SelectContent>
      </Select>
    </View>
  );
}
