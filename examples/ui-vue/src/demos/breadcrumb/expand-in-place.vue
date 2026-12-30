<script setup lang="ts">
import {
  Breadcrumb,
  BreadcrumbButton,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  Button,
} from "@zerx-ui/vue";
import { ref, useTemplateRef, watch, type ComponentPublicInstance } from "vue";

const hidden = ["Workspace", "Projects", "Design system"];

const expanded = ref(false);
const nav = useTemplateRef<ComponentPublicInstance>("nav");

// 展开后焦点交给第一个露出来的链接。
watch(
  expanded,
  (value) => {
    if (value) (nav.value?.$el as HTMLElement | undefined)?.querySelectorAll("a")[1]?.focus();
  },
  { flush: "post" },
);
</script>

<template>
  <div style="display: flex; flex-direction: column; align-items: center; gap: 12px">
    <Breadcrumb ref="nav">
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink href="#home">Home</BreadcrumbLink>
        </BreadcrumbItem>
        <template v-if="expanded">
          <BreadcrumbItem v-for="name in hidden" :key="name">
            <BreadcrumbLink :href="`#${name}`">{{ name }}</BreadcrumbLink>
          </BreadcrumbItem>
        </template>
        <BreadcrumbItem v-else>
          <BreadcrumbButton label="Show 3 hidden steps" @click="expanded = true">
            <BreadcrumbEllipsis />
          </BreadcrumbButton>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <BreadcrumbLink href="#components">Components</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
    <Button variant="ghost" size="compact" :disabled="!expanded" @click="expanded = false">Collapse path</Button>
  </div>
</template>
