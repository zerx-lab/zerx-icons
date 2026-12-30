import { chevronRight, dots, filter, pin, plus, search, type Glyph } from "@zerx-ui/core/glyphs";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupAction,
  SidebarGroupActions,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuAction,
  SidebarMenuActions,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSkeleton,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
} from "@zerx-ui/solid";
import { createSignal, For, Show } from "solid-js";
import { Callouts, Frame, glyphs, Icon, IconAction, Page, UserRow, Workspace } from "./_shared.tsx";

type Count = "0" | "1" | "2" | "3";

interface Props {
  variant?: "sidebar" | "floating" | "inset";
  side?: "left" | "right";
  peek?: "none" | "hover" | "click";
  state?: "opened" | "closed" | "loading";
  headerPrimary?: "dropdown" | "logo" | "none";
  headerStack?: "horizontal" | "vertical";
  headerActions?: "0" | "1" | "2";
  sectionsCollapsible?: boolean;
  sectionActions?: Count;
  level1?: "menu" | "threads";
  level1Children?: boolean;
  level1Actions?: Count;
  level1Badges?: boolean;
  level2Icon?: boolean;
  level2Actions?: Count;
  level2Badges?: boolean;
  footerPrimary?: "dropdown" | "none";
  footerStack?: "horizontal" | "vertical";
  footerActions?: "0" | "1" | "2";
  footerCallout?: "none" | "inline" | "banner";
}

const actions = [
  { label: "Pin", glyph: pin },
  { label: "Filter", glyph: filter },
  { label: "More", glyph: dots },
];

const sections = [
  {
    name: "Workspace",
    rows: [
      { name: "Home", icon: glyphs.home, status: "idle" },
      { name: "Inbox", icon: glyphs.inbox, status: "unread" },
      { name: "Analytics", icon: glyphs.chart, status: "idle" },
    ],
  },
  {
    name: "Projects",
    rows: [
      { name: "Website redesign", icon: glyphs.folder, status: "unread" },
      { name: "Billing migration", icon: glyphs.folder, status: "idle" },
      { name: "Customer research", icon: glyphs.folder, status: "idle" },
    ],
  },
] as const;

const children = ["Overview", "Activity"];

function RowActions(props: { count: Count }) {
  const list = () => actions.slice(0, Number(props.count));
  const buttons = () => (
    <For each={list()}>
      {(action) => (
        <SidebarMenuAction label={action.label}>
          <Icon glyph={action.glyph} />
        </SidebarMenuAction>
      )}
    </For>
  );
  return (
    <Show when={list().length > 0}>
      <Show when={list().length > 1} fallback={buttons()}>
        <SidebarMenuActions>{buttons()}</SidebarMenuActions>
      </Show>
    </Show>
  );
}

function IconActions(props: { actions: { label: string; glyph: Glyph }[] }) {
  return <For each={props.actions}>{(action) => <IconAction label={action.label} glyph={action.glyph} />}</For>;
}

const headerButtons = [
  { label: "Search", glyph: search },
  { label: "New page", glyph: plus },
];

const footerButtons = [
  { label: "Invite people", glyph: glyphs.users },
  { label: "Favorites", glyph: glyphs.star },
];

export default function Playground(props: Props) {
  const [current, setCurrent] = createSignal("Home");

  const headerCount = () => Number(props.headerActions ?? "1");
  const header = () => <IconActions actions={headerButtons.slice(0, headerCount())} />;
  const footerCount = () => Number(props.footerActions ?? "2");
  const footer = () => <IconActions actions={footerButtons.slice(0, footerCount())} />;
  const sectionActions = () => props.sectionActions ?? "1";
  const level1 = () => props.level1 ?? "threads";

  const primary = () => (
    <>
      <Show when={(props.headerPrimary ?? "dropdown") === "dropdown"}>
        <Workspace />
      </Show>
      <Show when={props.headerPrimary === "logo"}>
        {/* 没有菜单时是不可交互的标志行。 */}
        <div data-part="workspace">
          <div
            style={{
              display: "flex",
              "align-items": "center",
              height: "32px",
              "padding-inline-start": "32px",
              "font-weight": "var(--zx-fw-semibold)",
              "font-variation-settings": '"opsz" var(--zx-opsz-semibold)',
            }}
          >
            Northwind
          </div>
          <span data-part="workspace-mark" aria-hidden="true">
            N
          </span>
        </div>
      </Show>
    </>
  );
  const user = () => (
    <Show when={(props.footerPrimary ?? "dropdown") === "dropdown"}>
      <UserRow />
    </Show>
  );
  const rows = (section: (typeof sections)[number]) => (
    <For each={section.rows}>
      {(row, index) => (
        <SidebarMenuItem>
          <Show when={props.state !== "loading"} fallback={<SidebarMenuSkeleton showIcon={level1() === "menu"} />}>
            <SidebarMenuButton
              icon={level1() === "menu" ? <Icon glyph={row.icon} /> : undefined}
              status={level1() === "menu" ? undefined : row.status}
              isActive={current() === row.name}
              onClick={() => setCurrent(row.name)}
            >
              {row.name}
              <Show when={props.level1Children && index() === 0}>
                <span data-part="row-chevron" data-open="" aria-hidden="true">
                  <Icon glyph={chevronRight} />
                </span>
              </Show>
            </SidebarMenuButton>
            <Show when={props.level1Badges}>
              <SidebarMenuBadge>{index() * 3 + 2}</SidebarMenuBadge>
            </Show>
            <RowActions count={props.level1Actions ?? "1"} />
            <Show when={props.level1Children && index() === 0}>
              <SidebarMenuSub>
                <For each={children}>
                  {(name, child) => (
                    <SidebarMenuSubItem>
                      <SidebarMenuSubButton
                        icon={(props.level2Icon ?? true) ? <Icon glyph={glyphs.book} /> : undefined}
                        isActive={current() === `${row.name}/${name}`}
                        onClick={() => setCurrent(`${row.name}/${name}`)}
                      >
                        {name}
                      </SidebarMenuSubButton>
                      <Show when={props.level2Badges ?? true}>
                        <SidebarMenuBadge>{child() + 1}</SidebarMenuBadge>
                      </Show>
                      <RowActions count={props.level2Actions ?? "1"} />
                    </SidebarMenuSubItem>
                  )}
                </For>
              </SidebarMenuSub>
            </Show>
          </Show>
        </SidebarMenuItem>
      )}
    </For>
  );

  return (
    // 换状态时重建,让初始开合重新生效。
    <Show when={props.state ?? "opened"} keyed>
      {(state) => (
        <Frame peek={props.peek ?? "none"} defaultOpen={state !== "closed"}>
          <Sidebar side={props.side ?? "left"} variant={props.variant ?? "inset"}>
            <SidebarHeader>
              <Show
                when={props.headerStack === "horizontal"}
                fallback={
                  <>
                    {primary()}
                    <Show when={headerCount() > 0}>
                      <SidebarGroupActions>{header()}</SidebarGroupActions>
                    </Show>
                  </>
                }
              >
                <div data-part="bar">
                  <Show when={props.headerPrimary !== "none"} fallback={<span />}>
                    {primary()}
                  </Show>
                  <SidebarGroupActions>{header()}</SidebarGroupActions>
                </div>
              </Show>
            </SidebarHeader>
            <SidebarContent>
              <For each={sections}>
                {(section) => (
                  <SidebarGroup collapsible={props.sectionsCollapsible ?? true}>
                    <SidebarGroupLabel>{section.name}</SidebarGroupLabel>
                    <Show when={sectionActions() === "1"}>
                      <SidebarGroupAction label="Add">
                        <Icon glyph={plus} />
                      </SidebarGroupAction>
                    </Show>
                    <Show when={Number(sectionActions()) > 1}>
                      <SidebarGroupActions>
                        <IconActions actions={actions.slice(0, Number(sectionActions()))} />
                      </SidebarGroupActions>
                    </Show>
                    <SidebarMenu>{rows(section)}</SidebarMenu>
                  </SidebarGroup>
                )}
              </For>
            </SidebarContent>
            <SidebarFooter>
              <Show when={(props.footerCallout ?? "none") !== "none" && props.footerCallout} keyed>
                {(callout) => <Callouts banner={callout === "banner"} />}
              </Show>
              <Show
                when={(props.footerStack ?? "horizontal") === "horizontal"}
                fallback={
                  <>
                    <Show when={footerCount() > 0}>
                      <SidebarGroupActions>{footer()}</SidebarGroupActions>
                    </Show>
                    {user()}
                  </>
                }
              >
                <div data-part="bar">
                  <Show when={(props.footerPrimary ?? "dropdown") === "dropdown"} fallback={<span />}>
                    <UserRow />
                  </Show>
                  <SidebarGroupActions>{footer()}</SidebarGroupActions>
                </div>
              </Show>
            </SidebarFooter>
          </Sidebar>
          <Page title={current()} />
        </Frame>
      )}
    </Show>
  );
}
