<script lang="ts">
  import type { ComponentProps } from "svelte";
  import Composer from "./Composer.svelte";

  let props: ComponentProps<typeof Composer> = $props();
</script>

<div style="width: 100%; max-width: 520px">
  <!-- 预置附件只在挂载时生效,切换开关要重建。 -->
  {#key props.attachments}<Composer {...props} />{/key}
</div>
