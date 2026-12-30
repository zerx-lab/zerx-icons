<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/switch.css";
  import { switchAttrs, switchBehavior, switchTrackAttrs } from "@zerx-ui/core/switch";
  import { behavior, controllable, mergeProps } from "./adapter.svelte";
  import type { SwitchProps } from "./switch";

  let {
    label,
    checked = $bindable(),
    defaultChecked = false,
    onCheckedChange,
    disabled,
    size,
    class: className,
    ref = $bindable(),
    ...rest
  }: SwitchProps = $props();

  const uid = $props.id();
  const labelId = `zx-${uid}`;
  const selected = controllable(
    () => checked,
    (next) => {
      checked = next;
    },
    () => defaultChecked,
    (next) => onCheckedChange?.(next),
  );

  const toggle = behavior(switchBehavior, () => ({
    checked: selected.current,
    disabled,
    onCheckedChange: (next: boolean) => {
      selected.current = next;
    },
  }));
  const attrs = $derived(switchAttrs({ checked: selected.current, disabled, size }));
</script>

<div bind:this={ref} {...mergeProps(rest, { ...attrs })} class={[attrs.class, className]} {@attach toggle}>
  <button {...switchTrackAttrs({ checked: selected.current, disabled, labelId })} type="button">
    <span data-part="thumb" aria-hidden="true"></span>
  </button>
  <span data-part="label" id={labelId}>{label}</span>
</div>
