import { computed, signal, View } from "nsh";
import { Button, DropdownContent, DropdownEmpty, DropdownMenu, DropdownSearch, DropdownTrigger, MenuItem } from "zerx-ui-nsh";
import { filterByQuery } from "./query";

const countries = [
  "Argentina",
  "Australia",
  "Brazil",
  "Canada",
  "Chile",
  "Denmark",
  "Egypt",
  "Finland",
  "France",
  "Germany",
  "India",
  "Italy",
  "Japan",
  "Kenya",
  "Mexico",
  "Norway",
  "Portugal",
  "Spain",
];

export default function Searchable() {
  const query = signal("");
  const country = signal("Japan");
  const matches = computed(() => filterByQuery(countries, query()));

  return (
    <View class="flex-1 items-center">
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">{country()}</Button>
        </DropdownTrigger>
        <DropdownContent>
          <DropdownSearch value={query()} onValueChange={(event) => query.set(event.value)} />
          <Each of={matches()}>
            {(name) => (
              <MenuItem value={name()} label={name()} checked={name() === country()} onSelect={() => country.set(name())} />
            )}
          </Each>
          <If when={matches().length === 0}>
            <DropdownEmpty>No countries found</DropdownEmpty>
          </If>
        </DropdownContent>
      </DropdownMenu>
    </View>
  );
}
