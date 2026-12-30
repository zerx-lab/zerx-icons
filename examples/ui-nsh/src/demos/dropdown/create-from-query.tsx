import { computed, signal, View } from "nsh";
import { Button, DropdownContent, DropdownMenu, DropdownSearch, DropdownTrigger, Icon, MenuItem } from "zerx-ui-nsh";
import { canCreate, createItemLabel, filterByQuery } from "./query";

export default function CreateFromQuery() {
  const tags = signal(["Design", "Engineering", "Marketing", "Research", "Sales"]);
  const picked = signal(["Design"]);
  const query = signal("");
  const matches = computed(() => filterByQuery(tags(), query()));
  const create = () => {
    const tag = query().trim();
    tags.update((list) => [...list, tag]);
    picked.update((list) => [...list, tag]);
    query.set("");
  };

  return (
    <View class="flex-1 items-center">
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">{`Tags (${picked().length})`}</Button>
        </DropdownTrigger>
        <DropdownContent multiple>
          <DropdownSearch value={query()} onValueChange={(event) => query.set(event.value)} placeholder="Find or create…" />
          <Each of={matches()}>
            {(tag) => (
              <MenuItem
                value={tag()}
                label={tag()}
                checked={picked().includes(tag())}
                onSelect={() =>
                  picked.update((list) =>
                    list.includes(tag()) ? list.filter((other) => other !== tag()) : [...list, tag()],
                  )
                }
              />
            )}
          </Each>
          <If when={canCreate(query(), tags())}>
            <MenuItem
              value="create"
              label={createItemLabel(query())}
              icon={<Icon d="M12 5v14M5 12h14" />}
              closeOnClick={false}
              onSelect={create}
            />
          </If>
        </DropdownContent>
      </DropdownMenu>
    </View>
  );
}
