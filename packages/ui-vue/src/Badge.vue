<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/badge.css";
import { badgeAttrs, badgeDotAttrs, badgeHasDot, badgeLabelAttrs } from "@zerx-ui/core/badge";
import { badgeProps } from "./badge.props.ts";

const props = defineProps(badgeProps);
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <span v-bind="badgeAttrs(props)">
    <span v-if="badgeHasDot(props.variant)" v-bind="badgeDotAttrs()"></span>
    <span v-bind="badgeLabelAttrs()"><slot /></span>
  </span>
</template>
