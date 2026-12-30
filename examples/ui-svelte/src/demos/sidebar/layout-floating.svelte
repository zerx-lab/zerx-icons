<script lang="ts">
  import AppSidebar from "./_app.svelte";
  import Frame from "./_Frame.svelte";
  import Page from "./_Page.svelte";
</script>

<Frame>
  <AppSidebar variant="floating" />
  <Page title="Home" note="The sidebar is a raised card floating over the page." />
</Frame>
