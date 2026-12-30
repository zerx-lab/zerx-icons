<script setup lang="ts">
// CodeBlock 的复制按钮,不对外导出。
import {
  CODE_CHECK_PATH,
  CODE_CROSS_PATHS,
  CODE_RESULT_VIEWBOX,
  codeCopyTooltip,
  type CodeCopyState,
} from "@zerx-ui/core/code-block";
import { copy } from "@zerx-ui/core/glyphs";
import * as swap from "@zerx-ui/core/primitives/swap";
import type { PropType } from "vue";
import { useBehavior } from "./adapter.ts";
import Button from "./Button.vue";
import Icon from "./Icon.vue";
import Tooltip from "./Tooltip.vue";

const props = defineProps({
  state: { type: Object as PropType<CodeCopyState>, required: true },
});

const NONE = {};
const icon = useBehavior(swap.behavior, () => NONE);
</script>

<template>
  <Tooltip :content="codeCopyTooltip(props.state)" :open="props.state.result && props.state.engaged ? true : undefined">
    <Button variant="ghost" size="icon-compact" label="Copy code" data-part="copy">
      <span :ref="icon.ref" class="zx-swap" data-part="copy-icon">
        <span data-part="swap-item" :data-active="props.state.result ? undefined : ''"><Icon :glyph="copy" /></span>
        <span data-part="swap-item" data-result="copied" :data-active="props.state.result === 'copied' ? '' : undefined">
          <svg :viewBox="CODE_RESULT_VIEWBOX" aria-hidden="true">
            <path :d="CODE_CHECK_PATH" pathLength="1" />
          </svg>
        </span>
        <span data-part="swap-item" data-result="failed" :data-active="props.state.result === 'failed' ? '' : undefined">
          <svg :viewBox="CODE_RESULT_VIEWBOX" aria-hidden="true">
            <path v-for="path in CODE_CROSS_PATHS" :key="path" :d="path" pathLength="1" />
          </svg>
        </span>
      </span>
    </Button>
  </Tooltip>
  <span data-part="sr" role="status" aria-live="polite"></span>
</template>
