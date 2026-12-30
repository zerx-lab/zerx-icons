<script lang="ts">
  import { radioGroupAttrs, radioGroupBehavior } from "@zerx-ui/core/radio-group";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/radio-group.css";
  import { behavior, controllable, mergeProps } from "./adapter.svelte";
  import { radioGroupContext } from "./context";
  import type { RadioGroupProps } from "./radio-group";

  let {
    value = $bindable(),
    defaultValue,
    onValueChange,
    size,
    name,
    required = false,
    ariaLabel,
    children,
    class: className,
    ref = $bindable(),
    ...rest
  }: RadioGroupProps = $props();

  const uid = $props.id();
  const selected = controllable<string | undefined>(
    () => value,
    (next) => {
      value = next;
    },
    () => defaultValue,
    (next) => {
      if (next !== undefined) onValueChange?.(next);
    },
  );
  // 只传了 required 时用生成的 id 作 name;没有表单字段时不渲染原生 radio。
  const field = $derived(name ?? (required ? `zx-${uid}` : undefined));
  let mountedItems = $state(0);

  radioGroupContext.set({
    get value() {
      return selected.current;
    },
    get name() {
      return field;
    },
    get required() {
      return required;
    },
    itemMounted: () => {
      mountedItems += 1;
    },
  });

  const group = behavior(radioGroupBehavior, () => {
    // 隐藏 input 后出现(name 后传、行后加)时也要 update 一次,行为才同步得到它。
    void field;
    void mountedItems;
    return {
      value: selected.current,
      onValueChange: (next: string) => {
        selected.current = next;
      },
    };
  });
  const attrs = $derived(radioGroupAttrs({ size, ariaLabel }));
</script>

<div bind:this={ref} {...mergeProps(rest, { ...attrs })} class={[attrs.class, className]} {@attach group}>
  <div data-part="indicator" aria-hidden="true"></div>
  <div data-part="highlight" aria-hidden="true"></div>
  {@render children?.()}
  <div data-part="focus-ring" aria-hidden="true"></div>
</div>
