<script lang="ts">
  import { shortcutPlatformContext } from "./context";
  import type { ShortcutPlatformProps } from "./kbd";

  let { mac, children }: ShortcutPlatformProps = $props();

  shortcutPlatformContext.set(() => mac);
</script>

{@render children?.()}
