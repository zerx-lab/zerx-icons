<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/color-picker.css";
import {
  channelValue,
  colorChannels,
  colorEyedropperAttrs,
  colorFormatAttrs,
  colorPanelAttrs,
  colorPanelStyle,
  colorSquareAttrs,
  colorSquareBehavior,
  colorSwatchCellAttrs,
  colorSwatchesBehavior,
  eyedropperSupported,
  hexText,
  normalizeColor,
  pickColor,
  pickScreenColor,
  setChannel,
  swatchOf,
  swatchSelected,
  type ColorState,
} from "@zerx-ui/core/color-picker";
import { chevronDown, eyedropper } from "@zerx-ui/core/glyphs";
import { computed, inject, onMounted, provide, shallowRef, type PropType } from "vue";
import { surfaceKey, useBehavior, useControllable } from "./adapter.ts";
import { colorPanelProps } from "./color-picker.props.ts";
import type { ColorController } from "./color-state.ts";
import ColorPickerChannelInput from "./ColorPickerChannelInput.vue";
import ColorPickerFormatList from "./ColorPickerFormatList.vue";
import ColorPickerHexInput from "./ColorPickerHexInput.vue";
import DropdownMenu from "./DropdownMenu.vue";
import DropdownTrigger from "./DropdownTrigger.vue";
import Icon from "./Icon.vue";
import Slider from "./Slider.vue";
import Tooltip from "./Tooltip.vue";
import TooltipGroup from "./TooltipGroup.vue";

const props = defineProps({
  ...colorPanelProps,
  state: { type: Object as PropType<ColorController>, required: true },
  inPopover: Boolean,
});

const { model, change, selectFormat } = props.state;
const format = props.state.format;
const color = computed(() => model.value.color);
const substrate = inject(surfaceKey, () => 1);
// 嵌在页面里时面板自己抬了一层,里面的弹层要在它之上;弹层里已经由 Popover 抬过。
if (!props.inPopover) provide(surfaceKey, () => Math.max(substrate(), 3));
const canPick = shallowRef(false);
onMounted(() => (canPick.value = eyedropperSupported()));

const square = useBehavior(colorSquareBehavior, () => ({
  s: color.value.s,
  v: color.value.v,
  onChange: (next: { s: number; v: number }) =>
    change({ color: { ...model.value.color, ...next }, okHue: model.value.okHue }),
}));
const formatOpen = useControllable<boolean>(
  () => props.formatOpen,
  props.defaultFormatOpen,
  () => {},
);
const swatchCells = computed(() => props.swatches?.map(swatchOf) ?? []);
const swatches = useBehavior(colorSwatchesBehavior, () => ({ onPick: pick }));

function commit(next: ColorState | null): void {
  if (next) change(next);
}
function pick(input: string): void {
  commit(pickColor(model.value, input));
}
function pickFromScreen(): void {
  void pickScreenColor().then((picked) => picked && pick(picked));
}
const setHue = (next: unknown) => change({ color: { ...model.value.color, h: Number(next) }, okHue: undefined });
const setAlpha = (next: unknown) =>
  change({ color: { ...model.value.color, a: Number(next) / 100 }, okHue: model.value.okHue });
</script>

<template>
  <div
    v-bind="colorPanelAttrs({ size: props.size, substrate: substrate(), popover: props.inPopover })"
    :style="colorPanelStyle(color)"
  >
    <div v-bind="colorSquareAttrs()" :ref="square.ref">
      <span data-part="thumb" aria-hidden="true"></span>
      <span data-part="ghost" aria-hidden="true"></span>
    </div>
    <Slider
      data-part="hue"
      label="Hue"
      size="compact"
      :min="0"
      :max="360"
      :step="1"
      hide-fill
      :value="Math.round(color.h)"
      track-background="var(--zx-color-hue-track)"
      thumb-color="hsl(var(--zx-color-hue) 100% 50%)"
      thumb-border-color="rgb(255 255 255 / 0.9)"
      @value-change="setHue"
    />
    <Slider
      data-part="alpha"
      label="Alpha"
      size="compact"
      :min="0"
      :max="100"
      :step="1"
      hide-fill
      :value="Math.round(color.a * 100)"
      track-background="var(--zx-color-alpha-track)"
      thumb-color="rgb(var(--zx-color-rgb))"
      thumb-border-color="rgb(255 255 255 / 0.9)"
      @value-change="setAlpha"
    />
    <div data-part="row">
      <DropdownMenu v-model:open="formatOpen" :size="props.size">
        <DropdownTrigger>
          <button type="button" v-bind="colorFormatAttrs()">
            <span>{{ format.toUpperCase() }}</span>
            <Icon :glyph="chevronDown" />
          </button>
        </DropdownTrigger>
        <ColorPickerFormatList :format="format" :stealth="props.defaultFormatOpen" @select="selectFormat" />
      </DropdownMenu>
      <button v-if="canPick && !props.hideEyedropper" type="button" v-bind="colorEyedropperAttrs()" @click="pickFromScreen">
        <Icon :glyph="eyedropper" />
      </button>
    </div>
    <div data-part="fields" :data-format="format">
      <TooltipGroup :delay-duration="300">
        <Tooltip v-if="format === 'hex'" content="Hex" :side-offset="8">
          <label data-part="hex">
            <span aria-hidden="true">#</span>
            <ColorPickerHexInput :text="hexText(color)" @commit="pick" />
          </label>
        </Tooltip>
        <Tooltip v-for="spec in colorChannels[format]" :key="`${format}-${spec.channel}`" :content="spec.label" :side-offset="8">
          <label data-part="channel">
            <ColorPickerChannelInput
              :spec="spec"
              :value="channelValue(color, spec.channel, model.okHue)"
              @commit="change(setChannel(model, spec, $event))"
            />
          </label>
        </Tooltip>
      </TooltipGroup>
    </div>
    <div v-if="swatchCells.length > 0" data-part="swatches" :ref="swatches.ref">
      <div data-part="highlight" aria-hidden="true"></div>
      <TooltipGroup :delay-duration="300">
        <template v-for="(item, index) in swatchCells" :key="index">
          <!-- 省略 `#` 的 hex 不是合法 CSS,归一后再画;命名色原样。 -->
          <Tooltip v-if="item.label" :content="item.label" :side-offset="2">
            <button type="button" v-bind="colorSwatchCellAttrs(item.color, item.label, swatchSelected(color, item.color))">
              <span data-part="chip" :style="{ '--zx-swatch': normalizeColor(item.color) ?? item.color }"></span>
            </button>
          </Tooltip>
          <button v-else type="button" v-bind="colorSwatchCellAttrs(item.color, item.label, swatchSelected(color, item.color))">
            <span data-part="chip" :style="{ '--zx-swatch': normalizeColor(item.color) ?? item.color }"></span>
          </button>
        </template>
      </TooltipGroup>
    </div>
  </div>
</template>
