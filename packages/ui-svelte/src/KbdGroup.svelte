<script lang="ts">
  import { kbdAttrs, kbdGroupAttrs, kbdGroupCaps } from "@zerx-ui/core/kbd";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/kbd.css";
  import type { KbdGroupProps } from "./kbd";
  import { useMacPlatform } from "./shortcut.svelte";

  let { keys, tone, class: className, ref = $bindable(), ...rest }: KbdGroupProps = $props();

  const mac = useMacPlatform();
  const attrs = kbdGroupAttrs();
  const caps = $derived(kbdGroupCaps(keys, mac.current));
</script>

<span bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} dir="ltr">
  {#each caps as cap, index (`${cap}-${index}`)}
    <kbd {...kbdAttrs({ tone, text: cap })}>{cap}</kbd>
  {/each}
</span>
