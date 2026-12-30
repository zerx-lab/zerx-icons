<script setup lang="ts">
import { confirmationAnnounceAttrs, confirmationAttrs } from "@zerx-ui/core/banner";
import { computed, shallowRef, useId, watch } from "vue";
import { confirmationProps } from "./banner.props.ts";
import BannerAction from "./BannerAction.vue";
import BannerActions from "./BannerActions.vue";
import BannerFrame from "./BannerFrame.vue";
import BannerTitle from "./BannerTitle.vue";
import ConfirmationResult from "./ConfirmationResult.vue";

const props = defineProps(confirmationProps);
const emit = defineEmits<{ approve: []; deny: [] }>();
const slots = defineSlots<{ title?(): unknown; description?(): unknown; icon?(): unknown }>();

const base = useId();
const ids = { title: `${base}-title`, description: `${base}-description` };
// 只有亲眼见过提问的结果才播进场;一挂上就已回答的直接显示。
const asked = shallowRef(props.state === "requested");
watch(
  () => props.state,
  (state) => {
    if (state === "requested") asked.value = true;
  },
  { flush: "sync" },
);
const answer = computed(() =>
  props.state === "requested" ? "" : props.state === "approved" ? props.approvedLabel : props.deniedLabel,
);
// 插槽的增减不是响应式的,所以是函数:每次渲染时算。
const described = () => Boolean(props.description || slots.description);
</script>

<template>
  <BannerFrame
    open
    :status="props.status"
    :contrast="props.contrast"
    :size="props.size"
    :surface="confirmationAttrs(ids, described())"
  >
    <template v-if="$slots.icon" #icon><slot name="icon" /></template>
    <BannerTitle :id="ids.title"><slot name="title">{{ props.title }}</slot></BannerTitle>
    <div v-if="described()" data-part="description" :id="ids.description">
      <slot name="description">{{ props.description }}</slot>
    </div>
    <BannerActions>
      <template v-if="props.state === 'requested'">
        <BannerAction variant="primary" @click="emit('approve')">{{ props.approveLabel }}</BannerAction>
        <BannerAction variant="ghost" @click="emit('deny')">{{ props.denyLabel }}</BannerAction>
      </template>
      <ConfirmationResult v-else :appear="asked" :approved="props.state === 'approved'" :label="answer" />
    </BannerActions>
    <span v-bind="confirmationAnnounceAttrs()">{{ answer }}</span>
  </BannerFrame>
</template>
