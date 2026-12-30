<script setup lang="ts">
import {
  BREADCRUMB_MENU,
  Breadcrumb,
  BreadcrumbButton,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  MenuItem,
  Tooltip,
} from "@zerx-ui/vue";
import { computed, ref } from "vue";
import Icon from "./_Icon.vue";

const props = withDefaults(
  defineProps<{
    steps?: "2" | "3" | "4" | "5" | "6";
    collapse?: "never" | "overflow" | "always";
    reveal?: "menu" | "expand";
    separator?: "chevron" | "slash";
    icons?: boolean;
    stepDropdown?: boolean;
    openOnHover?: boolean;
    longName?: boolean;
  }>(),
  {
    steps: "6",
    collapse: "overflow",
    reveal: "menu",
    separator: "chevron",
    icons: false,
    stepDropdown: true,
    openOnHover: true,
    longName: false,
  },
);

const names = ["Home", "Workspace", "Projects", "Design system", "Components", "Breadcrumb"];
const siblings = ["Components", "Guides", "Design tokens"];
const long = "Quarterly planning and roadmap review for the platform team";
const folder = "M4 7a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z";

const count = computed(() => Number(props.steps));
const measured = ref(0);
const expanded = ref(false);
const open = ref(false);
const sibling = ref("Components");

// 首页加上最后 count - 1 步。
const path = computed(() => {
  const list = [names[0] as string, ...names.slice(names.length - count.value + 1)];
  if (props.longName && count.value > 2) list[count.value - 2] = long;
  return list;
});
const hidden = computed(() =>
  expanded.value || props.collapse === "never"
    ? 0
    : props.collapse === "always"
      ? Math.max(0, count.value - 3)
      : measured.value,
);
const middle = computed(() => path.value.slice(hidden.value + 1, -1));

function reveal(): void {
  if (props.reveal === "expand") expanded.value = true;
}
</script>

<template>
  <!-- 换设置时重建,展开状态与测量从头来。 -->
  <div :key="`${props.steps}-${props.collapse}-${props.reveal}`" style="width: 360px; max-width: 100%">
    <Breadcrumb :separator="props.separator === 'slash' ? '/' : undefined">
      <BreadcrumbList
        :count="props.collapse === 'overflow' && !expanded ? count : undefined"
        @hidden-change="measured = $event"
      >
        <BreadcrumbItem>
          <BreadcrumbLink href="#home">
            <Icon v-if="props.icons" :d="folder" />
            {{ path[0] }}
          </BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem v-if="hidden > 0">
          <BreadcrumbButton v-if="props.reveal === 'expand'" :label="`Show ${hidden} hidden steps`" @click="reveal">
            <BreadcrumbEllipsis />
          </BreadcrumbButton>
          <DropdownMenu v-else v-model:open="open">
            <Tooltip :content="`${hidden} hidden steps`" side="bottom" :open="props.openOnHover || open ? false : undefined">
              <DropdownTrigger :open-on-hover="props.openOnHover" :close-delay="150">
                <BreadcrumbButton :label="`Show ${hidden} hidden steps`">
                  <BreadcrumbEllipsis />
                </BreadcrumbButton>
              </DropdownTrigger>
            </Tooltip>
            <DropdownContent :class="BREADCRUMB_MENU">
              <MenuItem v-for="name in path.slice(1, hidden + 1)" :key="name" :value="name" :label="name" />
            </DropdownContent>
          </DropdownMenu>
        </BreadcrumbItem>
        <BreadcrumbItem v-for="(name, index) in middle" :key="name">
          <DropdownMenu v-if="props.stepDropdown && index === middle.length - 1">
            <DropdownTrigger :open-on-hover="props.openOnHover" :close-delay="150">
              <BreadcrumbButton>
                <Icon v-if="props.icons" :d="folder" />
                {{ name === "Components" ? sibling : name }}
              </BreadcrumbButton>
            </DropdownTrigger>
            <DropdownContent :class="BREADCRUMB_MENU">
              <MenuItem
                v-for="option in siblings"
                :key="option"
                :value="option"
                :label="option"
                :checked="option === sibling"
                @select="sibling = option"
              />
            </DropdownContent>
          </DropdownMenu>
          <BreadcrumbLink v-else :href="`#${name}`">
            <Icon v-if="props.icons" :d="folder" />
            {{ name }}
          </BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <BreadcrumbPage>
            <Icon v-if="props.icons" :d="folder" />
            {{ path[count - 1] }}
          </BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  </div>
</template>
