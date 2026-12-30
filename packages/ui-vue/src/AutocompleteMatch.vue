<script setup lang="ts">
import { autocompleteMatch } from "@zerx-ui/core/autocomplete";
import { computed } from "vue";
import { autocompleteMatchProps } from "./autocomplete.props.ts";

const props = defineProps(autocompleteMatchProps);
const parts = computed(() => autocompleteMatch(props.text, props.query));
</script>

<template>
  <!-- 三段之间不能有空白,所以写在一行。 -->
  <template v-if="!parts[1]">{{ props.text }}</template>
  <template v-else>{{ parts[0] }}<span data-part="match">{{ parts[1] }}</span>{{ parts[2] }}</template>
</template>
