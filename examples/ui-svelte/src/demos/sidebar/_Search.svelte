<script lang="ts">
  import { search } from "@zerx-ui/core/glyphs";
  import { KbdGroup, SidebarInput } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
</script>

<div data-part="search">
  <Icon glyph={search} />
  <SidebarInput placeholder="Search" aria-label="Search" />
  <KbdGroup keys="mod+k" data-part="search-keys" />
</div>
