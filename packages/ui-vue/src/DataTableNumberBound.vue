<script setup lang="ts">
/** 数字边界:保留键入中的文本(`-`、`1.`),解析出数字才写回。 */
import { shallowRef, watch } from "vue";
import { vFieldValue } from "./adapter.ts";

const props = defineProps({
  name: { type: String, required: true },
  placeholder: { type: String, required: true },
  value: Number,
});
const emit = defineEmits<{ change: [value: number | undefined] }>();

const parse = (text: string) => {
  const number = Number(text.replace(",", "."));
  return text.trim() === "" || Number.isNaN(number) ? undefined : number;
};
const format = () => (props.value === undefined ? "" : String(props.value));
const text = shallowRef(format());
watch(
  () => props.value,
  (value) => {
    if (parse(text.value) !== value) text.value = format();
  },
);

function onInput(event: Event): void {
  text.value = (event.target as HTMLInputElement).value;
  emit("change", parse(text.value));
}
</script>

<template>
  <input
    v-field-value="{ value: text }"
    data-part="input"
    inputmode="decimal"
    :aria-label="props.name"
    :placeholder="props.placeholder"
    @input="onInput"
  />
</template>
