<!-- 数字边界:保留键入中的文本(`-`、`1.`),解析出数字才写回。 -->
<script lang="ts">
  import { untrack } from "svelte";

  let {
    name,
    placeholder,
    value,
    onChange,
    ref = $bindable(),
  }: {
    name: string;
    placeholder: string;
    value: number | undefined;
    onChange: (value: number | undefined) => void;
    ref?: HTMLInputElement | null;
  } = $props();

  const parse = (text: string) => {
    const number = Number(text.replace(",", "."));
    return text.trim() === "" || Number.isNaN(number) ? undefined : number;
  };
  const show = (number: number | undefined) => (number === undefined ? "" : String(number));
  let text = $state(untrack(() => show(value)));
  $effect.pre(() => {
    const next = value;
    untrack(() => {
      if (parse(text) !== next) text = show(next);
    });
  });
</script>

<input
  bind:this={ref}
  data-part="input"
  inputmode="decimal"
  aria-label={name}
  {placeholder}
  value={text}
  oninput={(event) => {
    text = event.currentTarget.value;
    onChange(parse(text));
  }}
/>
