<script lang="ts">
  import AppSidebar from "./_app.svelte";
  import Frame from "./_Frame.svelte";
  import Page from "./_Page.svelte";
</script>

<Frame>
  <AppSidebar variant="inset" />
  <Page title="Home" note="The content is the card; the sidebar sits directly on the page." />
</Frame>
