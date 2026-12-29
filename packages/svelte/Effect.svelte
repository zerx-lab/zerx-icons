<script>
  import { effectAttributes, effectStyle, mountEffect } from "@zerx-icons/core/effect";
  import { untrack } from "svelte";

  // 改名:叫 effect 的变量会让 $effect 变成对它的 store 订阅。
  let { effect: source, size, label, colors, level, speed, paused, idle, activation, settle, sound, params, style = "", ...rest } = $props();
  const options = $derived({ colors, level, speed, paused, idle, activation, settle, sound, params });
  const side = $derived(effectStyle({ size }));
  let canvas = $state();
  let mounted;

  $effect(() => {
    mounted = mountEffect(canvas, source, untrack(() => options));
    return () => mounted.destroy();
  });
  $effect(() => mounted.update(options));
</script>

<canvas {...effectAttributes({ label })} {...rest} style="width:{side.width};height:{side.height};{style}" bind:this={canvas}></canvas>
