<script setup lang="ts">
import {
  Card,
  CardButton,
  CardDescription,
  CardFooter,
  CardGroup,
  CardHeader,
  CardImage,
  CardMedia,
  CardTitle,
  type CardButtonVariant,
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { computed, ref } from "vue";
import art from "./art.svg";
import { features } from "./features.ts";
import logo from "./logo.svg";

const props = withDefaults(
  defineProps<{
    media?: "icon" | "logo" | "image" | "none";
    description?: boolean;
    primaryButton?: boolean;
    secondaryButton?: boolean;
    ghostButton?: boolean;
    orientation?: "card" | "inline";
    columns?: "1" | "2" | "3";
    border?: "none" | "outlined";
    separated?: boolean;
    fluidHover?: boolean;
    coloredIcon?: boolean;
    selected?: boolean;
  }>(),
  { media: "icon", description: true, orientation: "card", columns: "2", border: "none", fluidHover: true },
);

const open = () => undefined;
const chosen = ref<readonly number[]>([1]);
const inline = computed(() => props.orientation === "inline");
const hasMedia = computed(() => props.media === "icon" || props.media === "logo");
const cards = computed(() =>
  Array.from({ length: props.columns === "3" ? 6 : 4 }, (_, index) => features[index % features.length]!),
);

const buttons = computed(() => {
  const list: (readonly [CardButtonVariant, string])[] = [];
  if (props.primaryButton) list.push(["primary", "Start"]);
  if (props.secondaryButton) list.push(["secondary", "Details"]);
  if (props.ghostButton) list.push(["ghost", "Open"]);
  // 横向且无图时按钮在行尾:primary 贴末端。
  if (inline.value && props.media !== "image") list.reverse();
  return list;
});

function toggle(index: number): void {
  if (!props.selected) return;
  chosen.value = chosen.value.includes(index) ? chosen.value.filter((at) => at !== index) : [...chosen.value, index];
}
</script>

<template>
  <div style="width: 100%; max-width: 560px">
    <CardGroup
      :orientation="props.orientation"
      :columns="inline ? 1 : Number(props.columns)"
      :border="props.border"
      :separated="props.separated || props.media === 'image'"
      :fluid-hover="props.fluidHover"
    >
      <Card
        v-for="(feature, index) in cards"
        :key="index"
        :selected="props.selected && chosen.includes(index)"
        @click="toggle(index)"
      >
        <CardImage v-if="props.media === 'image'" :src="art" />
        <CardMedia
          v-if="inline && hasMedia"
          :logo="props.media === 'logo' ? logo : undefined"
          :size="32"
          :accent="props.coloredIcon && !props.fluidHover"
        >
          <template #icon><Icon :glyph="feature.icon" /></template>
        </CardMedia>
        <CardHeader>
          <CardMedia
            v-if="!inline && hasMedia"
            :logo="props.media === 'logo' ? logo : undefined"
            :size="32"
            :accent="props.coloredIcon && !props.fluidHover"
          >
            <template #icon><Icon :glyph="feature.icon" /></template>
          </CardMedia>
          <CardTitle>{{ feature.title }}</CardTitle>
          <CardDescription v-if="props.description">{{ feature.description }}</CardDescription>
        </CardHeader>
        <CardFooter v-if="buttons.length > 0">
          <CardButton v-for="[variant, label] in buttons" :key="variant" :variant="variant" @click="open">{{ label }}</CardButton>
        </CardFooter>
      </Card>
    </CardGroup>
  </div>
</template>
