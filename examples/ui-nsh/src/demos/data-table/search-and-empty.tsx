import { signal, View } from "nsh";
import { DataTable, DataTableProvider, DataTableSearch, DataTableTitle, type DataTableColumn } from "zerx-ui-nsh";
import { members, roles } from "./_data";

const columns: DataTableColumn[] = [
  { id: "name", header: "Name", grow: true },
  { id: "email", header: "Email" },
  { id: "role", header: "Role", type: "select", options: roles },
  { id: "team", header: "Team" },
];

export default function SearchAndEmpty() {
  const query = signal("");
  return (
    <DataTableProvider
      data={members}
      columns={columns}
      defaultPageSize={6}
      search={query()}
      onSearchChange={({ search }) => query.set(typeof search === "string" ? search : search.query)}
    >
      <View class="flex-row flex-wrap items-center gap-1 mb-1">
        <View class="mr-auto">
          <DataTableTitle as="h2">People</DataTableTitle>
        </View>
        <DataTableSearch collapsible={false} placeholder="Search everything…" />
      </View>
      <DataTable
        ariaLabel="People"
        empty={{ title: "No one matches", description: "Try a name, an email or a team.", action: "Clear search" }}
        onEmptyAction={() => query.set("")}
      />
    </DataTableProvider>
  );
}
