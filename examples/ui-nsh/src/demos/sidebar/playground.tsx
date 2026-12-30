import { signal, Text, View } from "nsh";
import {
  Icon,
  Sidebar,
  SidebarBar,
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
  SidebarProvider,
  SidebarRowChevron,
  SidebarWorkspace,
  type SidebarPeek,
  type SidebarSide,
  type SidebarVariant,
} from "zerx-ui-nsh";

import { Callouts, frame, glyphs, IconAction, Page, UserRow, Workspace } from "./_shared";

type Count = "0" | "1" | "2" | "3";

interface Props {
  variant?: SidebarVariant;
  side?: SidebarSide;
  peek?: SidebarPeek;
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
  { label: "Pin", glyph: "pin" },
  { label: "Filter", glyph: "filter" },
  { label: "More", glyph: "dots" },
] as const;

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
  const buttons = () =>
    list().map((action) => (
      <SidebarMenuAction label={action.label}>
        <Icon name={action.glyph} />
      </SidebarMenuAction>
    ));
  return (
    <>
      {list().length === 0 ? null : list().length === 1 ? buttons() : <SidebarMenuActions>{buttons()}</SidebarMenuActions>}
    </>
  );
}

export default function Playground(props: Props) {
  // 换状态时整个预览框重建(默认开合只读一次);分组能否折叠也只读一次
  const key = () => `${props.state ?? "opened"}:${props.sectionsCollapsible ?? true}`;
  return <Each of={[key()]}>{() => <Preview {...props} />}</Each>;
}

function Preview(props: Props) {
  const current = signal("Home");
  const state = () => props.state ?? "opened";
  const level1 = () => props.level1 ?? "threads";
  const sectionActions = () => Number(props.sectionActions ?? "1");
  const callout = () => props.footerCallout ?? "none";

  const primary = () => {
    switch (props.headerPrimary ?? "dropdown") {
      case "dropdown":
        return <Workspace />;
      case "logo":
        // 没有菜单时是不可交互的标志行。
        return (
          <SidebarWorkspace mark="N">
            <View class="justify-center h-8 pl-8">
              <Text class="font-semibold">Northwind</Text>
            </View>
          </SidebarWorkspace>
        );
      default:
        return null;
    }
  };

  const headerButtons = () =>
    [
      { label: "Search", glyph: "search" as const },
      { label: "New page", glyph: "plus" as const },
    ].slice(0, Number(props.headerActions ?? "1"));
  const header = () => headerButtons().map((button) => <IconAction label={button.label} name={button.glyph} />);

  const footerButtons = () =>
    [
      { label: "Invite people", d: glyphs.users },
      { label: "Favorites", d: glyphs.star },
    ].slice(0, Number(props.footerActions ?? "2"));
  const footer = () => footerButtons().map((button) => <IconAction label={button.label} d={button.d} />);
  const user = () => ((props.footerPrimary ?? "dropdown") === "dropdown" ? <UserRow /> : null);

  return (
    <SidebarProvider
      mobileBreakpoint={0}
      peek={props.peek ?? "none"}
      defaultOpen={state() !== "closed"}
      style={frame()}
    >
      <Sidebar side={props.side ?? "left"} variant={props.variant ?? "inset"}>
        <SidebarHeader>
          {(props.headerStack ?? "vertical") === "horizontal" ? (
            <SidebarBar>
              <View>{primary()}</View>
              <SidebarGroupActions>{header()}</SidebarGroupActions>
            </SidebarBar>
          ) : (
            <>
              {primary()}
              {headerButtons().length > 0 ? <SidebarGroupActions>{header()}</SidebarGroupActions> : null}
            </>
          )}
        </SidebarHeader>
        <SidebarContent>
          {sections.map((section) => (
            <SidebarGroup collapsible={props.sectionsCollapsible ?? true}>
              <SidebarGroupLabel>{section.name}</SidebarGroupLabel>
              {sectionActions() === 1 ? (
                <SidebarGroupAction label="Add">
                  <Icon name="plus" />
                </SidebarGroupAction>
              ) : null}
              {sectionActions() > 1 ? (
                <SidebarGroupActions>
                  {actions.slice(0, sectionActions()).map((action) => (
                    <IconAction label={action.label} name={action.glyph} />
                  ))}
                </SidebarGroupActions>
              ) : null}
              <SidebarMenu>
                {section.rows.map((row, index) =>
                  state() === "loading" ? (
                    <SidebarMenuItem>
                      <SidebarMenuSkeleton showIcon={level1() === "menu"} />
                    </SidebarMenuItem>
                  ) : (
                    <SidebarMenuItem>
                      <SidebarMenuButton
                        icon={level1() === "menu" ? <Icon d={row.icon} /> : undefined}
                        status={level1() === "threads" ? row.status : undefined}
                        isActive={current() === row.name}
                        onClick={() => current.set(row.name)}
                      >
                        {row.name}
                        {props.level1Children && index === 0 ? <SidebarRowChevron open /> : null}
                      </SidebarMenuButton>
                      {props.level1Badges ? <SidebarMenuBadge>{String(index * 3 + 2)}</SidebarMenuBadge> : null}
                      <RowActions count={props.level1Actions ?? "1"} />
                      {props.level1Children && index === 0 ? (
                        <SidebarMenuSub>
                          {children.map((name, child) => (
                            <SidebarMenuSubItem>
                              <SidebarMenuSubButton
                                icon={(props.level2Icon ?? true) ? <Icon d={glyphs.book} /> : undefined}
                                isActive={current() === `${row.name}/${name}`}
                                onClick={() => current.set(`${row.name}/${name}`)}
                              >
                                {name}
                              </SidebarMenuSubButton>
                              {(props.level2Badges ?? true) ? (
                                <SidebarMenuBadge>{String(child + 1)}</SidebarMenuBadge>
                              ) : null}
                              <RowActions count={props.level2Actions ?? "1"} />
                            </SidebarMenuSubItem>
                          ))}
                        </SidebarMenuSub>
                      ) : null}
                    </SidebarMenuItem>
                  ),
                )}
              </SidebarMenu>
            </SidebarGroup>
          ))}
        </SidebarContent>
        <SidebarFooter>
          {callout() !== "none" ? (
            <Each of={[callout()]}>{(kind) => <Callouts banner={kind() === "banner"} />}</Each>
          ) : null}
          {(props.footerStack ?? "horizontal") === "horizontal" ? (
            <SidebarBar>
              <View>{user()}</View>
              <SidebarGroupActions>{footer()}</SidebarGroupActions>
            </SidebarBar>
          ) : (
            <>
              {footerButtons().length > 0 ? <SidebarGroupActions>{footer()}</SidebarGroupActions> : null}
              {user()}
            </>
          )}
        </SidebarFooter>
      </Sidebar>
      <Page title={current()} />
    </SidebarProvider>
  );
}
