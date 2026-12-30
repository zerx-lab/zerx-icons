/** DataTable 示例共用的数据。 */

import type { DataTableOptionObject } from "zerx-ui-nsh";

/** `4200` → `$4,200`(QuickJS 没有 Intl 分组)。 */
export const money = (value: unknown) => `$${String(value).replace(/\B(?=(\d{3})+(?!\d))/g, ",")}`;

export const teams = ["Design", "Engineering", "Marketing", "Operations", "Sales"];

export interface Member {
  id: string;
  name: string;
  email: string;
  role: string;
  team: string;
  joined: string;
}

export const roles: DataTableOptionObject[] = [
  { value: "Owner", color: "violet" },
  { value: "Admin", color: "blue" },
  { value: "Member", color: "gray" },
  { value: "Guest", color: "amber" },
];

const person = (id: string, name: string, role: string, team: string, joined: string): Member => ({
  id,
  name,
  email: `${name.split(" ")[0]?.toLowerCase()}@acme.co`,
  role,
  team,
  joined,
});

export const members: Member[] = [
  person("m1", "Ava Chen", "Owner", "Design", "2023-02-14"),
  person("m2", "Noah Patel", "Admin", "Engineering", "2023-05-02"),
  person("m3", "Mia Rodriguez", "Member", "Marketing", "2023-08-21"),
  person("m4", "Liam Novak", "Member", "Engineering", "2023-11-06"),
  person("m5", "Zoe Okafor", "Admin", "Operations", "2024-01-30"),
  person("m6", "Ethan Brooks", "Guest", "Sales", "2024-03-12"),
  person("m7", "Isla Haddad", "Member", "Design", "2024-06-04"),
  person("m8", "Lucas Meyer", "Member", "Engineering", "2024-09-17"),
  person("m9", "Nora Lindqvist", "Member", "Sales", "2025-01-08"),
  person("m10", "Owen Tanaka", "Guest", "Marketing", "2025-04-22"),
  person("m11", "Priya Raman", "Member", "Operations", "2025-07-15"),
  person("m12", "Theo Martin", "Member", "Engineering", "2025-10-01"),
];

export interface Invoice {
  id: string;
  client: string;
  status: string;
  amount: number;
  issued: string;
}

export const invoiceStatuses: DataTableOptionObject[] = [
  { value: "Paid", color: "green" },
  { value: "Open", color: "blue" },
  { value: "Overdue", color: "red" },
  { value: "Draft", color: "gray" },
];

const invoice = (number: number, client: string, status: string, amount: number, issued: string): Invoice => ({
  id: `INV-${number}`,
  client,
  status,
  amount,
  issued,
});

export const invoices: Invoice[] = [
  invoice(1042, "Northwind Traders", "Paid", 4200, "2026-09-03"),
  invoice(1043, "Globex", "Open", 1850, "2026-09-11"),
  invoice(1044, "Initech", "Overdue", 920, "2026-09-18"),
  invoice(1045, "Umbrella Health", "Paid", 12400, "2026-10-02"),
  invoice(1046, "Stark Labs", "Draft", 3100, "2026-10-09"),
  invoice(1047, "Wayne Logistics", "Open", 7600, "2026-10-21"),
  invoice(1048, "Hooli", "Paid", 2300, "2026-11-04"),
  invoice(1049, "Vehement Capital", "Overdue", 5400, "2026-11-12"),
  invoice(1050, "Soylent Foods", "Open", 640, "2026-11-25"),
  invoice(1051, "Massive Dynamic", "Paid", 8900, "2026-12-01"),
  invoice(1052, "Acme Studio", "Open", 1500, "2026-12-09"),
  invoice(1053, "Cyberdyne", "Draft", 2750, "2026-12-18"),
];

export interface Task {
  id: string;
  title: string;
  status: string;
  points: number;
  due: string;
  tags: string[];
  link: string;
}

export const taskStatuses: DataTableOptionObject[] = [
  { value: "Todo", color: "gray" },
  { value: "In progress", color: "blue" },
  { value: "In review", color: "amber" },
  { value: "Done", color: "green" },
];

export const taskTags: DataTableOptionObject[] = [
  { value: "bug", color: "red" },
  { value: "design", color: "pink" },
  { value: "docs", color: "teal" },
  { value: "infra", color: "indigo" },
];

const task = (
  id: string,
  title: string,
  status: string,
  points: number,
  due: string,
  tags: string[],
  link: string,
): Task => ({ id, title, status, points, due, tags, link });

export const tasks: Task[] = [
  task("t1", "Write the onboarding guide", "In progress", 3, "2026-12-31", ["docs"], "acme.co/onboarding"),
  task("t2", "Fix the date range off by one", "In review", 2, "2027-01-04", ["bug"], "acme.co/issues/412"),
  task("t3", "Redesign the billing page", "Todo", 8, "2027-01-15", ["design"], "acme.co/billing"),
  task("t4", "Move builds to the new runners", "Todo", 5, "2027-01-22", ["infra"], "acme.co/ci"),
  task("t5", "Audit keyboard shortcuts", "Done", 1, "2026-12-18", ["docs", "design"], "acme.co/keys"),
  task("t6", "Cache the search index", "In progress", 5, "2027-01-08", ["infra"], "acme.co/search"),
  task("t7", "Empty state illustrations", "Todo", 2, "2027-02-01", ["design"], "acme.co/empty"),
  task("t8", "Crash when pasting a table", "In progress", 3, "2027-01-05", ["bug"], "acme.co/issues/431"),
  task("t9", "Publish the API reference", "Done", 3, "2026-12-11", ["docs"], "acme.co/api"),
  task("t10", "Rotate the signing keys", "Todo", 2, "2027-01-29", ["infra"], "acme.co/security"),
];

export interface Account {
  id: string;
  company: string;
  owner: string;
  plan: string;
  region: string;
  seats: number;
  revenue: number;
  renewal: string;
  health: string;
}

export const plans: DataTableOptionObject[] = [
  { value: "Starter", color: "gray" },
  { value: "Team", color: "blue" },
  { value: "Enterprise", color: "violet" },
];

export const healthStates: DataTableOptionObject[] = [
  { value: "Healthy", color: "green" },
  { value: "At risk", color: "amber" },
  { value: "Churning", color: "red" },
];

const account = (
  id: string,
  company: string,
  owner: string,
  plan: string,
  region: string,
  seats: number,
  revenue: number,
  renewal: string,
  health: string,
): Account => ({ id, company, owner, plan, region, seats, revenue, renewal, health });

export const accounts: Account[] = [
  account("a1", "Northwind Traders", "Ava Chen", "Enterprise", "Europe", 240, 96000, "2027-03-01", "Healthy"),
  account("a2", "Globex", "Noah Patel", "Team", "North America", 48, 18200, "2027-01-15", "At risk"),
  account("a3", "Initech", "Mia Rodriguez", "Starter", "North America", 9, 1800, "2027-05-20", "Healthy"),
  account("a4", "Umbrella Health", "Liam Novak", "Enterprise", "Asia Pacific", 610, 212000, "2027-02-10", "Healthy"),
  account("a5", "Stark Labs", "Zoe Okafor", "Team", "Europe", 75, 27500, "2027-07-04", "Churning"),
  account("a6", "Wayne Logistics", "Ethan Brooks", "Enterprise", "North America", 320, 128000, "2027-04-18", "At risk"),
  account("a7", "Hooli", "Isla Haddad", "Team", "Asia Pacific", 33, 11900, "2027-09-02", "Healthy"),
  account("a8", "Soylent Foods", "Lucas Meyer", "Starter", "Europe", 6, 1200, "2027-06-11", "Healthy"),
];

export interface Step {
  id: string;
  step: string;
  owner: string;
  status: string;
}

export const checklist: Step[] = [
  { id: "s1", step: "Freeze the release branch", owner: "Noah", status: "Done" },
  { id: "s2", step: "Run the migration on staging", owner: "Priya", status: "Done" },
  { id: "s3", step: "Smoke test the sign-in flow", owner: "Liam", status: "In progress" },
  { id: "s4", step: "Update the changelog", owner: "Ava", status: "In progress" },
  { id: "s5", step: "Draft the announcement", owner: "Mia", status: "Todo" },
  { id: "s6", step: "Flip the feature flag", owner: "Theo", status: "Todo" },
  { id: "s7", step: "Watch error rates for an hour", owner: "Zoe", status: "Todo" },
];

export interface Entry {
  id: string;
  version: string;
  date: string;
  summary: string;
}

export const changelog: Entry[] = [
  {
    id: "v5",
    version: "2.4.0",
    date: "2026-12-16",
    summary:
      "Saved views can now be reordered by dragging their tabs, and the open view shows when it has unsaved changes so you never lose a filter by accident.",
  },
  {
    id: "v4",
    version: "2.3.2",
    date: "2026-11-30",
    summary: "Fixed a crash when pasting a table with merged cells.",
  },
  {
    id: "v3",
    version: "2.3.0",
    date: "2026-11-09",
    summary:
      "Date columns gained before, after and between filters. Presets cover the last 7 and 30 days, this month and this year.",
  },
  {
    id: "v2",
    version: "2.2.0",
    date: "2026-10-12",
    summary:
      "Sub-rows open into nested folders, and searching keeps the parent of every match visible: acme.co/releases/2026/10/sub-rows-and-search",
  },
  {
    id: "v1",
    version: "2.1.0",
    date: "2026-09-21",
    summary: "Columns can be frozen to either side from their header menu.",
  },
];

export interface Node {
  id: string;
  name: string;
  kind: string;
  size: number;
  modified: string;
  children?: Node[];
}

const file = (id: string, name: string, kind: string, size: number, modified: string): Node => ({
  id,
  name,
  kind,
  size,
  modified,
});

const folder = (id: string, name: string, children: Node[]): Node => ({
  id,
  name,
  kind: "Folder",
  size: children.reduce((sum, child) => sum + child.size, 0),
  modified: children.reduce((latest, child) => (child.modified > latest ? child.modified : latest), ""),
  children,
});

export const files: Node[] = [
  folder("design", "Design", [
    file("d1", "Brand guide.pdf", "PDF", 4200, "2026-11-18"),
    file("d2", "Icon set.fig", "Figma", 8600, "2026-12-02"),
    folder("mocks", "Mockups", [
      file("d3", "Billing page.fig", "Figma", 3100, "2026-12-20"),
      file("d4", "Onboarding.fig", "Figma", 2700, "2026-12-08"),
    ]),
  ]),
  folder("engineering", "Engineering", [
    file("e1", "Architecture.md", "Markdown", 24, "2026-12-27"),
    file("e2", "Migration plan.md", "Markdown", 12, "2026-12-14"),
    file("e3", "Load test.csv", "Spreadsheet", 940, "2026-10-30"),
  ]),
  folder("finance", "Finance", [
    file("f1", "Forecast 2027.xlsx", "Spreadsheet", 380, "2026-12-22"),
    file("f2", "Invoices.zip", "Archive", 15800, "2026-12-01"),
  ]),
  file("r1", "Readme.md", "Markdown", 6, "2026-09-05"),
];

export interface Payment {
  id: string;
  payer: string;
  method: string;
  amount: number;
  date: string;
}

export const payments: Payment[] = [
  { id: "p1", payer: "Northwind Traders", method: "Wire", amount: 4200, date: "2026-12-03" },
  { id: "p2", payer: "Globex", method: "Card", amount: 1850, date: "2026-12-07" },
  { id: "p3", payer: "Initech", method: "Card", amount: 920, date: "2026-12-09" },
  { id: "p4", payer: "Umbrella Health", method: "Wire", amount: 12400, date: "2026-12-12" },
  { id: "p5", payer: "Stark Labs", method: "Direct debit", amount: 3100, date: "2026-12-15" },
  { id: "p6", payer: "Hooli", method: "Card", amount: 2300, date: "2026-12-19" },
  { id: "p7", payer: "Soylent Foods", method: "Direct debit", amount: 640, date: "2026-12-23" },
];
