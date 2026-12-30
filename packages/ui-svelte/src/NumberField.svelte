<script lang="ts">
  import { numberFieldAttrs, numberFieldBehavior, type NumberFieldOptions } from "@zerx-ui/core/number-field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/number-field.css";
  import { behavior, controllable } from "./adapter.svelte";
  import { numberFieldContext } from "./context";
  import type { NumberFieldProps } from "./number-field";
  import NumberFieldGroup from "./NumberFieldGroup.svelte";

  let {
    value = $bindable(),
    defaultValue = null,
    onValueChange,
    min,
    max,
    step,
    largeStep,
    smallStep,
    format,
    locale,
    size,
    steppers = true,
    disabled = false,
    readOnly = false,
    invalid = false,
    placeholder,
    required,
    autoFocus,
    ariaLabel,
    ariaLabelledby,
    ariaDescribedby,
    id,
    name,
    children,
    class: className,
    ref = $bindable(),
    ...rest
  }: NumberFieldProps = $props();

  const uid = $props.id();
  const current = controllable(
    () => value,
    (next) => {
      value = next;
    },
    () => defaultValue,
    (next) => onValueChange?.(next),
  );
  const options: NumberFieldOptions = $derived({
    value: current.current,
    min,
    max,
    step,
    largeStep,
    smallStep,
    format,
    locale,
    size,
    steppers,
    disabled,
    readOnly,
    invalid,
  });
  const context = numberFieldContext.set({
    get options() {
      return options;
    },
    get inputId() {
      return id ?? `zx-${uid}`;
    },
    get input() {
      return { placeholder, required, autoFocus, ariaLabel, ariaLabelledby, ariaDescribedby };
    },
  });

  // 父级没接受新值时 `options` 不变;靠它让行为照样收到一次 `update`,把输入框退回去。
  let revision = $state(0);
  const field = behavior(numberFieldBehavior, () => {
    void revision;
    return {
      ...options,
      onValueChange: (next) => {
        current.current = next;
        revision++;
      },
      onInputKeyDown: (event) => context.onInputKeyDown?.(event),
    };
  });
  const attrs = $derived(numberFieldAttrs(options));
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach field}>
  {#if children}{@render children()}{:else}<NumberFieldGroup />{/if}
  {#if name !== undefined}<input type="hidden" {name} {disabled} value={current.current ?? ""} />{/if}
</div>
