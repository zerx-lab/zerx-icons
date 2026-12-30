import { chevronRight, dots, filter, pin, plus, search } from "@zerx-ui/core/glyphs";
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
} from "@zerx-ui/react";
import { Icon } from "@zerx-ui/react/icon";
import { useState } from "react";
import { Callouts, Frame, IconAction, Page, UserRow, Workspace, glyphs } from "./_shared.tsx";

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

function RowActions({ count }: { count: Count }) {
  const list = actions.slice(0, Number(count));
  if (list.length === 0) return null;
  const buttons = list.map((action) => (
    <SidebarMenuAction key={action.label} label={action.label}>
      <Icon glyph={action.glyph} />
    </SidebarMenuAction>
  ));
  return list.length === 1 ? buttons : <SidebarMenuActions>{buttons}</SidebarMenuActions>;
}

export default function Playground({
  variant = "inset",
  side = "left",
  peek = "none",
  state = "opened",
  headerPrimary = "dropdown",
  headerStack = "vertical",
  headerActions = "1",
  sectionsCollapsible = true,
  sectionActions = "1",
  level1 = "threads",
  level1Children = false,
  level1Actions = "1",
  level1Badges = false,
  level2Icon = true,
  level2Actions = "1",
  level2Badges = true,
  footerPrimary = "dropdown",
  footerStack = "horizontal",
  footerActions = "2",
  footerCallout = "none",
}: Props) {
  const [current, setCurrent] = useState("Home");
  const loading = state === "loading";

  const primary =
    headerPrimary === "dropdown" ? (
      <Workspace />
    ) : headerPrimary === "logo" ? (
      // 没有菜单时是不可交互的标志行。
      <div data-part="workspace">
        <div
          style={{
            display: "flex",
            alignItems: "center",
            height: 32,
            paddingInlineStart: 32,
            fontWeight: "var(--zx-fw-semibold)",
            fontVariationSettings: '"opsz" var(--zx-opsz-semibold)',
          }}
        >
          Northwind
        </div>
        <span data-part="workspace-mark" aria-hidden="true">
          N
        </span>
      </div>
    ) : null;
  const headerButtons = [
    { label: "Search", glyph: search },
    { label: "New page", glyph: plus },
  ].slice(0, Number(headerActions));
  const header = headerButtons.map((button) => <IconAction key={button.label} {...button} />);

  const footerButtons = [
    { label: "Invite people", glyph: glyphs.users },
    { label: "Favorites", glyph: glyphs.star },
  ]
    .slice(0, Number(footerActions))
    .map((button) => <IconAction key={button.label} {...button} />);
  const user = footerPrimary === "dropdown" ? <UserRow /> : null;

  return (
    <Frame key={state} peek={peek} defaultOpen={state !== "closed"}>
      <Sidebar side={side} variant={variant}>
        <SidebarHeader>
          {headerStack === "horizontal" ? (
            <div data-part="bar">
              {primary ?? <span />}
              <SidebarGroupActions>{header}</SidebarGroupActions>
            </div>
          ) : (
            <>
              {primary}
              {header.length > 0 && <SidebarGroupActions>{header}</SidebarGroupActions>}
            </>
          )}
        </SidebarHeader>
        <SidebarContent>
          {sections.map((section) => (
            <SidebarGroup key={section.name} collapsible={sectionsCollapsible}>
              <SidebarGroupLabel>{section.name}</SidebarGroupLabel>
              {sectionActions === "1" && (
                <SidebarGroupAction label="Add">
                  <Icon glyph={plus} />
                </SidebarGroupAction>
              )}
              {Number(sectionActions) > 1 && (
                <SidebarGroupActions>
                  {actions.slice(0, Number(sectionActions)).map((action) => (
                    <IconAction key={action.label} label={action.label} glyph={action.glyph} />
                  ))}
                </SidebarGroupActions>
              )}
              <SidebarMenu>
                {section.rows.map((row, index) =>
                  loading ? (
                    <SidebarMenuItem key={row.name}>
                      <SidebarMenuSkeleton showIcon={level1 === "menu"} />
                    </SidebarMenuItem>
                  ) : (
                    <SidebarMenuItem key={row.name}>
                      <SidebarMenuButton
                        {...(level1 === "menu" ? { icon: <Icon glyph={row.icon} /> } : { status: row.status })}
                        isActive={current === row.name}
                        onClick={() => setCurrent(row.name)}
                      >
                        {row.name}
                        {level1Children && index === 0 && (
                          <span data-part="row-chevron" data-open="" aria-hidden="true">
                            <Icon glyph={chevronRight} />
                          </span>
                        )}
                      </SidebarMenuButton>
                      {level1Badges && <SidebarMenuBadge>{index * 3 + 2}</SidebarMenuBadge>}
                      <RowActions count={level1Actions} />
                      {level1Children && index === 0 && (
                        <SidebarMenuSub>
                          {children.map((name, child) => (
                            <SidebarMenuSubItem key={name}>
                              <SidebarMenuSubButton
                                icon={level2Icon ? <Icon glyph={glyphs.book} /> : undefined}
                                isActive={current === `${row.name}/${name}`}
                                onClick={() => setCurrent(`${row.name}/${name}`)}
                              >
                                {name}
                              </SidebarMenuSubButton>
                              {level2Badges && <SidebarMenuBadge>{child + 1}</SidebarMenuBadge>}
                              <RowActions count={level2Actions} />
                            </SidebarMenuSubItem>
                          ))}
                        </SidebarMenuSub>
                      )}
                    </SidebarMenuItem>
                  ),
                )}
              </SidebarMenu>
            </SidebarGroup>
          ))}
        </SidebarContent>
        <SidebarFooter>
          {footerCallout !== "none" && <Callouts key={footerCallout} banner={footerCallout === "banner"} />}
          {footerStack === "horizontal" ? (
            <div data-part="bar">
              {user ?? <span />}
              <SidebarGroupActions>{footerButtons}</SidebarGroupActions>
            </div>
          ) : (
            <>
              {footerButtons.length > 0 && <SidebarGroupActions>{footerButtons}</SidebarGroupActions>}
              {user}
            </>
          )}
        </SidebarFooter>
      </Sidebar>
      <Page title={current} />
    </Frame>
  );
}
