<script lang="ts">
  import { TableOfContents } from "@zerx-ui/svelte";

  let { side = "left", levels = "3" }: { side?: "left" | "right"; levels?: "2" | "3" } = $props();

  const sections = [
    { id: "toc-playground-intro", label: "Introduction", level: 1 },
    { id: "toc-playground-concepts", label: "Core concepts", level: 1 },
    { id: "toc-playground-projects", label: "Projects", level: 2 },
    { id: "toc-playground-members", label: "Members and roles", level: 2 },
    { id: "toc-playground-guests", label: "Guest access", level: 3 },
    { id: "toc-playground-billing", label: "Billing", level: 1 },
    { id: "toc-playground-invoices", label: "Invoices", level: 2 },
    { id: "toc-playground-tax", label: "Tax numbers", level: 3 },
    { id: "toc-playground-support", label: "Support", level: 1 },
  ] as const;

  const items = $derived(
    sections.map((section) => ({ ...section, level: Math.min(section.level, Number(levels)) as 1 | 2 | 3 })),
  );
</script>

<div style="position: relative; width: 100%; height: 380px">
  <article
    tabindex="-1"
    style="height: 100%; overflow-y: auto; padding: {side === 'left' ? '0 24px 0 72px' : '0 72px 0 24px'}"
  >
    {#each items as section (section.id)}
      <section>
        <h2 id={section.id} style="margin: 0; padding: 24px 0 8px; font-size: {section.level === 1 ? 16 : 14}px">
          {section.label}
        </h2>
        <p style="margin: 0; color: var(--zx-muted-foreground)">
          Everything in this section applies to every workspace. Settings made on a project take priority over
          the workspace defaults, and members see the change the next time the page loads.
        </p>
      </section>
    {/each}
  </article>
  <div style="position: absolute; top: 0; bottom: 0; {side}: 24px; display: flex; align-items: center">
    <TableOfContents {items} {side} />
  </div>
</div>
