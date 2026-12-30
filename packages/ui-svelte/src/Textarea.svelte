<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/textarea.css";
  import { textareaAttrs } from "@zerx-ui/core/textarea";
  import { untrack } from "svelte";
  import { mergeProps } from "./adapter.svelte";
  import { textValue } from "./text-value.svelte";
  import type { TextareaProps } from "./textarea";

  let {
    size,
    invalid = false,
    value = $bindable(),
    defaultValue,
    onValueChange,
    ariaLabel,
    readOnly,
    autoFocus,
    maxLength,
    class: className,
    ref = $bindable(),
    ...rest
  }: TextareaProps = $props();

  const controlled = untrack(() => value !== undefined);
  // 只用于首次渲染(服务端渲染出内容),之后由 `textValue` 写。
  const initial = untrack(() => value ?? defaultValue ?? "");
  const core = $derived(textareaAttrs({ size, invalid }));
  const attrs = $derived(
    mergeProps(rest, { ...core, class: undefined }, {
      "aria-label": ariaLabel,
      readonly: readOnly,
      autofocus: autoFocus,
      maxlength: maxLength,
    }),
  );
  const text = textValue(
    () => value,
    (next) => {
      value = next;
      onValueChange?.(next);
    },
  );
</script>

<textarea
  bind:this={ref}
  {...attrs}
  class={[core.class, className]}
  value={initial}
  defaultValue={controlled ? value : initial}
  {@attach text}
></textarea>
