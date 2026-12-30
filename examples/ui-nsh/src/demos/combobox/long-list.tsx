import { View } from "nsh";
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, Icon } from "zerx-ui-nsh";

const zones = [
  "Honolulu",
  "Anchorage",
  "Los Angeles",
  "Vancouver",
  "Denver",
  "Mexico City",
  "Chicago",
  "New York",
  "Toronto",
  "São Paulo",
  "Reykjavík",
  "London",
  "Lisbon",
  "Berlin",
  "Madrid",
  "Cairo",
  "Nairobi",
  "Dubai",
  "Mumbai",
  "Bangkok",
  "Singapore",
  "Shanghai",
  "Tokyo",
  "Sydney",
  "Auckland",
];

const globe = "M12 4a8 8 0 1 1 0 16a8 8 0 1 1 0-16zM4 12h16M12 4c3 3 3 13 0 16M12 4c-3 3-3 13 0 16";

export default function LongList() {
  return (
    <View class="h-[388px] flex-row items-start justify-center">
      <Combobox items={zones}>
        <ComboboxInput ariaLabel="Time zone" placeholder="Search time zones…" style={{ width: 240 }} />
        <ComboboxContent>
          <ComboboxList renderItem={(item) => <ComboboxItem value={item.value} icon={<Icon d={globe} />} />} />
          <ComboboxEmpty>No time zone found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </View>
  );
}
