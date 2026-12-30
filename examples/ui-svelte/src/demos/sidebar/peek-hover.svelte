<script lang="ts">
  import AppSidebar from "./_app.svelte";
  import Frame from "./_Frame.svelte";
  import Page from "./_Page.svelte";
</script>

<Frame peek="hover">
  <AppSidebar />
  <Page title="Home" note="Drag the edge to resize. Click it or press [ to collapse, then hover the edge to float the sidebar." />
</Frame>
