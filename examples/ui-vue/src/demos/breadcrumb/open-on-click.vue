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
import { ref } from "vue";

const hidden = ["Workspace", "Projects", "Design system"];
const sections = ["Components", "Guides", "Design tokens"];

const open = ref(false);
const section = ref("Components");
</script>

<template>
  <Breadcrumb>
    <BreadcrumbList>
      <BreadcrumbItem>
        <BreadcrumbLink href="#home">Home</BreadcrumbLink>
      </BreadcrumbItem>
      <BreadcrumbItem>
        <DropdownMenu v-model:open="open">
          <Tooltip content="3 hidden steps" side="bottom" :open="open ? false : undefined">
            <DropdownTrigger>
              <BreadcrumbButton label="Show 3 hidden steps">
                <BreadcrumbEllipsis />
              </BreadcrumbButton>
            </DropdownTrigger>
          </Tooltip>
          <DropdownContent :class="BREADCRUMB_MENU">
            <MenuItem v-for="name in hidden" :key="name" :value="name" :label="name" />
          </DropdownContent>
        </DropdownMenu>
      </BreadcrumbItem>
      <BreadcrumbItem>
        <DropdownMenu>
          <DropdownTrigger>
            <BreadcrumbButton>{{ section }}</BreadcrumbButton>
          </DropdownTrigger>
          <DropdownContent :class="BREADCRUMB_MENU">
            <MenuItem
              v-for="name in sections"
              :key="name"
              :value="name"
              :label="name"
              :checked="name === section"
              @select="section = name"
            />
          </DropdownContent>
        </DropdownMenu>
      </BreadcrumbItem>
      <BreadcrumbItem>
        <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
      </BreadcrumbItem>
    </BreadcrumbList>
  </Breadcrumb>
</template>
