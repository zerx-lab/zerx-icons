<script lang="ts">
  import AppSidebar from "./_app.svelte";
  import Frame from "./_Frame.svelte";
  import Page from "./_Page.svelte";
</script>

<Frame peek="click" defaultOpen={false}>
  <AppSidebar />
  <Page title="Home" note="Click the left edge to float the sidebar. Press Escape or click outside to put it away." />
</Frame>
