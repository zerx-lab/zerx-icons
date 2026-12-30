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
} from "@zerx-ui/vue";

const hidden = ["Workspace", "Projects", "Design system"];
</script>

<template>
  <Breadcrumb>
    <BreadcrumbList>
      <BreadcrumbItem>
        <BreadcrumbLink href="#home">Home</BreadcrumbLink>
      </BreadcrumbItem>
      <BreadcrumbItem>
        <DropdownMenu>
          <DropdownTrigger open-on-hover :close-delay="150">
            <BreadcrumbButton label="Show 3 hidden steps">
              <BreadcrumbEllipsis />
            </BreadcrumbButton>
          </DropdownTrigger>
          <DropdownContent :class="BREADCRUMB_MENU">
            <MenuItem v-for="name in hidden" :key="name" :value="name" :label="name" />
          </DropdownContent>
        </DropdownMenu>
      </BreadcrumbItem>
      <BreadcrumbItem>
        <BreadcrumbLink href="#components">Components</BreadcrumbLink>
      </BreadcrumbItem>
      <BreadcrumbItem>
        <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
      </BreadcrumbItem>
    </BreadcrumbList>
  </Breadcrumb>
</template>
