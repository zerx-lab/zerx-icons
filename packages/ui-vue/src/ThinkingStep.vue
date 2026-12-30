<script setup lang="ts">
import { thinkingStepAttrs, thinkingStepBehavior, thinkingStepBodyAttrs, thinkingStepsHref } from "@zerx-ui/core/thinking-steps";
import { computed } from "vue";
import { useBehavior } from "./adapter.ts";
import { thinkingStepProps } from "./thinking-steps.props.ts";

const props = defineProps(thinkingStepProps);
const slots = defineSlots<{ default?(): unknown; icon?(): unknown; meta?(): unknown }>();

// `pending` 时什么都不渲染;节点出现时建行为,卸下时销毁。
const step = useBehavior(thinkingStepBehavior, () => ({ delay: props.delay }));
const link = computed(() => thinkingStepsHref(props.href));
</script>

<template>
  <div v-if="props.status !== 'pending'" v-bind="thinkingStepAttrs()" :ref="step.ref">
    <div data-part="collapse-content">
      <div v-bind="thinkingStepBodyAttrs({ status: props.status })">
        <span data-part="rail" aria-hidden="true">
          <span v-if="props.showIcon && slots.icon" data-part="icon"><slot name="icon" /></span>
          <span v-else data-part="dot"></span>
          <span v-if="!props.isLast" data-part="connector"></span>
        </span>
        <div data-part="column">
          <div data-part="line">
            <span data-part="step-label" :data-zx-shimmer="props.status === 'active' ? '' : undefined">
              <a v-if="link" data-part="link" :href="link" target="_blank" rel="noreferrer">{{ props.label }}<span data-part="sr">{{ " (opens in a new tab)" }}</span></a>
              <template v-else>{{ props.label }}</template>
              <template v-if="props.status === 'active'">…</template>
            </span>
            <span v-if="slots.meta || props.meta !== undefined" data-part="meta"><slot name="meta">{{ props.meta }}</slot></span>
          </div>
          <div v-if="props.description" data-part="description">{{ props.description }}</div>
          <slot />
        </div>
      </div>
    </div>
  </div>
</template>
