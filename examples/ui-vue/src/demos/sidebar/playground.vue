<script setup lang="ts">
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
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { computed, h, ref } from "vue";
import { Callouts, Frame, IconAction, Page, UserRow, Workspace, glyphs } from "./_shared.ts";

type Count = "0" | "1" | "2" | "3";

const props = withDefaults(
  defineProps<{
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
  }>(),
  {
    variant: "inset",
    side: "left",
    peek: "none",
    state: "opened",
    headerPrimary: "dropdown",
    headerStack: "vertical",
    headerActions: "1",
    sectionsCollapsible: true,
    sectionActions: "1",
    level1: "threads",
    level1Children: false,
    level1Actions: "1",
    level1Badges: false,
    level2Icon: true,
    level2Actions: "1",
    level2Badges: true,
    footerPrimary: "dropdown",
    footerStack: "horizontal",
    footerActions: "2",
    footerCallout: "none",
  },
);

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

/** 行尾动作:一个直接放,多个进一组。 */
function RowActions({ count }: { count: Count }) {
  const list = actions.slice(0, Number(count));
  if (list.length === 0) return null;
  const buttons = list.map((action) =>
    h(SidebarMenuAction, { key: action.label, label: action.label }, { default: () => h(Icon, { glyph: action.glyph }) }),
  );
  return list.length === 1 ? buttons : h(SidebarMenuActions, null, { default: () => buttons });
}
RowActions.props = ["count"];

/** 没有菜单时是不可交互的标志行。 */
function Logo() {
  return h("div", { "data-part": "workspace" }, [
    h(
      "div",
      {
        style: {
          display: "flex",
          alignItems: "center",
          height: "32px",
          paddingInlineStart: "32px",
          fontWeight: "var(--zx-fw-semibold)",
          fontVariationSettings: '"opsz" var(--zx-opsz-semibold)',
        },
      },
      "Northwind",
    ),
    h("span", { "data-part": "workspace-mark", "aria-hidden": "true" }, "N"),
  ]);
}

const current = ref("Home");
const loading = computed(() => props.state === "loading");

const headerButtons = computed(() =>
  [
    { label: "Search", glyph: search },
    { label: "New page", glyph: plus },
  ].slice(0, Number(props.headerActions)),
);
const footerButtons = computed(() =>
  [
    { label: "Invite people", glyph: glyphs.users },
    { label: "Favorites", glyph: glyphs.star },
  ].slice(0, Number(props.footerActions)),
);
</script>

<template>
  <Frame :key="props.state" :peek="props.peek" :default-open="props.state !== 'closed'">
    <Sidebar :side="props.side" :variant="props.variant">
      <SidebarHeader>
        <div v-if="props.headerStack === 'horizontal'" data-part="bar">
          <Workspace v-if="props.headerPrimary === 'dropdown'" />
          <Logo v-else-if="props.headerPrimary === 'logo'" />
          <span v-else></span>
          <SidebarGroupActions>
            <IconAction v-for="button in headerButtons" :key="button.label" :label="button.label" :glyph="button.glyph" />
          </SidebarGroupActions>
        </div>
        <template v-else>
          <Workspace v-if="props.headerPrimary === 'dropdown'" />
          <Logo v-else-if="props.headerPrimary === 'logo'" />
          <SidebarGroupActions v-if="headerButtons.length > 0">
            <IconAction v-for="button in headerButtons" :key="button.label" :label="button.label" :glyph="button.glyph" />
          </SidebarGroupActions>
        </template>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup v-for="section in sections" :key="section.name" :collapsible="props.sectionsCollapsible">
          <SidebarGroupLabel>{{ section.name }}</SidebarGroupLabel>
          <SidebarGroupAction v-if="props.sectionActions === '1'" label="Add">
            <Icon :glyph="plus" />
          </SidebarGroupAction>
          <SidebarGroupActions v-if="Number(props.sectionActions) > 1">
            <IconAction
              v-for="action in actions.slice(0, Number(props.sectionActions))"
              :key="action.label"
              :label="action.label"
              :glyph="action.glyph"
            />
          </SidebarGroupActions>
          <SidebarMenu>
            <SidebarMenuItem v-for="(row, index) in section.rows" :key="row.name">
              <SidebarMenuSkeleton v-if="loading" :show-icon="props.level1 === 'menu'" />
              <template v-else>
                <SidebarMenuButton
                  :status="props.level1 === 'menu' ? undefined : row.status"
                  :is-active="current === row.name"
                  @click="current = row.name"
                >
                  <template v-if="props.level1 === 'menu'" #icon><Icon :glyph="row.icon" /></template>
                  {{ row.name }}
                  <span v-if="props.level1Children && index === 0" data-part="row-chevron" data-open="" aria-hidden="true">
                    <Icon :glyph="chevronRight" />
                  </span>
                </SidebarMenuButton>
                <SidebarMenuBadge v-if="props.level1Badges">{{ index * 3 + 2 }}</SidebarMenuBadge>
                <RowActions :count="props.level1Actions" />
                <SidebarMenuSub v-if="props.level1Children && index === 0">
                  <SidebarMenuSubItem v-for="(name, child) in children" :key="name">
                    <SidebarMenuSubButton
                      :is-active="current === `${row.name}/${name}`"
                      @click="current = `${row.name}/${name}`"
                    >
                      <template v-if="props.level2Icon" #icon><Icon :glyph="glyphs.book" /></template>
                      {{ name }}
                    </SidebarMenuSubButton>
                    <SidebarMenuBadge v-if="props.level2Badges">{{ child + 1 }}</SidebarMenuBadge>
                    <RowActions :count="props.level2Actions" />
                  </SidebarMenuSubItem>
                </SidebarMenuSub>
              </template>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroup>
      </SidebarContent>
      <SidebarFooter>
        <Callouts v-if="props.footerCallout !== 'none'" :key="props.footerCallout" :banner="props.footerCallout === 'banner'" />
        <div v-if="props.footerStack === 'horizontal'" data-part="bar">
          <UserRow v-if="props.footerPrimary === 'dropdown'" />
          <span v-else></span>
          <SidebarGroupActions>
            <IconAction v-for="button in footerButtons" :key="button.label" :label="button.label" :glyph="button.glyph" />
          </SidebarGroupActions>
        </div>
        <template v-else>
          <SidebarGroupActions v-if="footerButtons.length > 0">
            <IconAction v-for="button in footerButtons" :key="button.label" :label="button.label" :glyph="button.glyph" />
          </SidebarGroupActions>
          <UserRow v-if="props.footerPrimary === 'dropdown'" />
        </template>
      </SidebarFooter>
    </Sidebar>
    <Page :title="current" />
  </Frame>
</template>
