<script setup lang="ts">
/** 把子树里的弹层挂到指定容器;`provide` 不是响应式的,容器换了要靠 `key` 重建本组件。 */
import { inject, provide } from "vue";
import { portalKey } from "./adapter.ts";

const props = defineProps({ container: Object });
defineSlots<{ default?(): unknown }>();

const target = (props.container as HTMLElement | undefined) ?? inject(portalKey, undefined);
if (target) provide(portalKey, target);
</script>

<template>
  <slot />
</template>
