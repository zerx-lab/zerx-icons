<script lang="ts">
  import { TableOfContents, useHeadings } from "@zerx-ui/svelte";

  const headings = [
    ["h2", "toc-headings-install", "Installation"],
    ["h3", "toc-headings-packages", "Package managers"],
    ["h3", "toc-headings-manual", "Manual setup"],
    ["h2", "toc-headings-theming", "Theming"],
    ["h3", "toc-headings-tokens", "Color tokens"],
    ["h3", "toc-headings-dark", "Following the system color scheme and overriding it per region"],
    ["h2", "toc-headings-upgrading", "Upgrading"],
  ] as const;

  const article = useHeadings();
</script>

<div style="position: relative; width: 100%; height: 380px">
  <article {@attach article.attach} tabindex="-1" style="height: 100%; overflow-y: auto; padding: 0 72px 0 24px">
    {#each headings as [tag, id, title] (id)}
      <section>
        <svelte:element this={tag} {id} style="margin: 0; padding: 24px 0 8px; font-size: {tag === 'h2' ? 16 : 14}px">
          {title}
        </svelte:element>
        <p style="margin: 0; color: var(--zx-muted-foreground)">
          Add the package, import the stylesheet once and render a component. Nothing else needs configuring, and
          every value you might want to change is a CSS variable.
        </p>
        <p style="color: var(--zx-muted-foreground)">
          The defaults are chosen to look right on their own, so start there and adjust only what your product
          actually needs.
        </p>
      </section>
    {/each}
  </article>
  <div style="position: absolute; top: 0; bottom: 0; right: 24px; display: flex; align-items: center">
    <TableOfContents items={article.items} side="right" />
  </div>
</div>
