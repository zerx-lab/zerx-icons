import { computed, signal, View } from "nsh";
import { Button, DropdownContent, DropdownEmpty, DropdownMenu, DropdownSearch, DropdownTrigger, MenuItem } from "zerx-ui-nsh";
import { filterByQuery } from "./query";

const labels = ["Accessibility", "Bug", "Design", "Documentation", "Enhancement", "Performance", "Question", "Security"];

export default function SearchableMultiple() {
  const query = signal("");
  const picked = signal(["Bug"]);
  const matches = computed(() => filterByQuery(labels, query()));
  return (
    <View class="flex-1 items-center">
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">{`Labels (${picked().length})`}</Button>
        </DropdownTrigger>
        <DropdownContent multiple>
          <DropdownSearch value={query()} onValueChange={(event) => query.set(event.value)} placeholder="Search labels…" />
          <Each of={matches()}>
            {(label) => (
              <MenuItem
                value={label()}
                label={label()}
                checked={picked().includes(label())}
                onSelect={() =>
                  picked.update((list) =>
                    list.includes(label()) ? list.filter((other) => other !== label()) : [...list, label()],
                  )
                }
              />
            )}
          </Each>
          <If when={matches().length === 0}>
            <DropdownEmpty>No labels found</DropdownEmpty>
          </If>
        </DropdownContent>
      </DropdownMenu>
    </View>
  );
}
