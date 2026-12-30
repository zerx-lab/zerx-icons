<script setup lang="ts">
import { cardPartAttrs } from "@zerx-ui/core/card";
import { inject } from "vue";
import { cardTitleKey } from "./card.props.ts";

defineSlots<{ default?(): unknown }>();

const id = inject(cardTitleKey, undefined);
</script>

<template>
  <div v-bind="cardPartAttrs('title')" :id="id">
    <span data-part="title-sizer" aria-hidden="true"><slot /></span>
    <span data-part="title-text"><slot /></span>
  </div>
</template>
