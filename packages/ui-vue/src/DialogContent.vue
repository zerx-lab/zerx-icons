<script setup lang="ts">
import {
  dialogCloseButtonAttrs,
  dialogCloseButtonOptions,
  dialogContentAttrs,
  dialogContentBehavior,
  dialogScrimAttrs,
  dialogSurface,
} from "@zerx-ui/core/dialog";
import { close } from "@zerx-ui/core/glyphs";
import { inject, mergeProps, provide } from "vue";
import { Portal, surfaceKey, useBehavior, useHeld } from "./adapter.ts";
import Button from "./Button.vue";
import { dialogContentProps, useDialog } from "./dialog.props.ts";
import Icon from "./Icon.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps(dialogContentProps);
defineSlots<{ default?(): unknown }>();

const dialog = useDialog();
const substrate = inject(surfaceKey, () => 1);
provide(surfaceKey, () => dialogSurface(substrate()));

const { mounted, release } = useHeld(dialog.open);
const panel = useBehavior(dialogContentBehavior, () => ({
  open: dialog.open(),
  modal: dialog.modal(),
  onOpenChange: dialog.setOpen,
  onExitComplete: release,
}));
</script>

<template>
  <Portal v-if="mounted" :disabled="props.contained">
    <div v-bind="dialogScrimAttrs({ contained: props.contained, modal: dialog.modal() })"></div>
    <div
      v-bind="
        mergeProps(
          { ...dialogContentAttrs({ ...props, modal: dialog.modal(), ids: dialog.ids, substrate: substrate() }) },
          $attrs,
        )
      "
      :ref="panel.ref"
    >
      <slot />
      <Button
        v-if="props.showCloseButton"
        v-bind="{ ...dialogCloseButtonOptions, ...dialogCloseButtonAttrs() }"
        @click="dialog.setOpen(false)"
      >
        <Icon :glyph="close" />
      </Button>
    </div>
  </Portal>
</template>
