<script lang="ts">
  import { Banner, BannerTitle } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";

  const bell = { viewBox: "0 0 24 24", paths: ["M6 16v-5a6 6 0 0 1 12 0v5l1.5 2h-15z", "M10 21h4"] } as const;
</script>

<div style="width: 100%; max-width: 520px">
  <Banner status="info">
    {#snippet icon()}<Icon glyph={bell} />{/snippet}
    <BannerTitle>3 components added since your last visit</BannerTitle>
  </Banner>
</div>
