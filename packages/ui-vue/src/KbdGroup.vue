<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/kbd.css";
import { kbdAttrs, kbdGroupAttrs, kbdGroupCaps } from "@zerx-ui/core/kbd";
import { computed } from "vue";
import { kbdGroupProps, useMac } from "./kbd.props.ts";

const props = defineProps(kbdGroupProps);
const mac = useMac();
const caps = computed(() => kbdGroupCaps(props.keys, mac.value));
</script>

<template>
  <span v-bind="kbdGroupAttrs()" dir="ltr">
    <kbd v-for="(cap, index) in caps" :key="`${cap}-${index}`" v-bind="kbdAttrs({ tone: props.tone, text: cap })">{{ cap }}</kbd>
  </span>
</template>
