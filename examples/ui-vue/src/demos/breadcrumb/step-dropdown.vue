<script setup lang="ts">
import {
  BREADCRUMB_MENU,
  Breadcrumb,
  BreadcrumbButton,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  MenuItem,
} from "@zerx-ui/vue";
import { ref } from "vue";

const sections = ["Components", "Guides", "Design tokens", "Changelog"];

const section = ref("Components");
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
