<script lang="ts">
  import { Banner, BannerAction, BannerActions, BannerTitle, Button } from "@zerx-ui/svelte";
  import Page from "./page.svelte";

  let open = $state(true);
</script>

{#snippet action()}
  <Button variant="ghost" size="compact" onClick={() => (open = true)}>Replay</Button>
{/snippet}

{#snippet banner()}
  <Banner variant="fixed" status="warning" dismissible bind:open>
    <BannerTitle>Scheduled maintenance tonight at 22:00 UTC</BannerTitle>
    <BannerActions>
      <BannerAction>Details</BannerAction>
    </BannerActions>
  </Banner>
{/snippet}

<Page height={300} {action} {banner} />
