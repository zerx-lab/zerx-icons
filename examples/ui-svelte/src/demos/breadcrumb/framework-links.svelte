<script lang="ts">
  import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
  } from "@zerx-ui/svelte";
  import Link from "./_Link.svelte";
</script>

<Breadcrumb>
  <BreadcrumbList>
    <BreadcrumbItem>
      <BreadcrumbLink>
        Home
        {#snippet child(props, content)}
          <Link {...props} to="/">{@render content()}</Link>
        {/snippet}
      </BreadcrumbLink>
    </BreadcrumbItem>
    <BreadcrumbItem>
      <BreadcrumbLink>
        Settings
        {#snippet child(props, content)}
          <Link {...props} to="/settings">{@render content()}</Link>
        {/snippet}
      </BreadcrumbLink>
    </BreadcrumbItem>
    <BreadcrumbItem>
      <BreadcrumbPage>Members</BreadcrumbPage>
    </BreadcrumbItem>
  </BreadcrumbList>
</Breadcrumb>
