<script lang="ts">
  import {
    Banner,
    BannerAction,
    BannerActions,
    BannerDescription,
    BannerTitle,
    Button,
    type BannerContrast,
    type BannerStatus,
    type BannerVariant,
  } from "@zerx-ui/svelte";
  import type { Attachment } from "svelte/attachments";
  import Page, { bars } from "./page.svelte";

  const copy: Record<BannerStatus, { title: string; description: string; actions: readonly [string, string, string] }> = {
    default: {
      title: "A new version is ready",
      description: "Restart the app to finish updating.",
      actions: ["Restart", "Release notes", "Later"],
    },
    info: {
      title: "New components are available",
      description: "Run the install command again to get the latest versions.",
      actions: ["Copy command", "Changes", "Later"],
    },
    success: {
      title: "Your changes are live",
      description: "The site was published two minutes ago.",
      actions: ["View site", "Share", "Undo"],
    },
    warning: {
      title: "Scheduled maintenance tonight at 22:00 UTC",
      description: "The API will be read only for about fifteen minutes.",
      actions: ["Review plan", "Status page", "Remind me"],
    },
    error: {
      title: "The build failed",
      description: "Type errors in two files stopped the deploy.",
      actions: ["View logs", "Retry", "Ignore"],
    },
  };

  let {
    variant = "inline",
    status = "success",
    contrast = "low",
    description = true,
    primaryAction = true,
    secondaryAction = true,
    ghostAction = false,
    dismissible = true,
  }: {
    variant?: BannerVariant;
    status?: BannerStatus;
    contrast?: BannerContrast;
    description?: boolean;
    primaryAction?: boolean;
    secondaryAction?: boolean;
    ghostAction?: boolean;
    dismissible?: boolean;
  } = $props();

  let open = $state(true);
  const text = $derived(copy[status]);

  /** 记住出现过的最大高度:横幅关掉后页面不缩。 */
  const holdHeight: Attachment<HTMLDivElement> = (node) => {
    let tallest = 0;
    const observer = new ResizeObserver(() => {
      if (node.offsetHeight <= tallest) return;
      tallest = node.offsetHeight;
      node.style.minHeight = `${tallest}px`;
    });
    observer.observe(node);
    return () => observer.disconnect();
  };
</script>

{#snippet banner()}
  <Banner {variant} {status} {contrast} {dismissible} bind:open>
    <BannerTitle>{text.title}</BannerTitle>
    {#if description}<BannerDescription>{text.description}</BannerDescription>{/if}
    {#if primaryAction || secondaryAction || ghostAction}
      <BannerActions>
        {#if primaryAction}<BannerAction variant="primary">{text.actions[0]}</BannerAction>{/if}
        {#if secondaryAction}<BannerAction>{text.actions[1]}</BannerAction>{/if}
        {#if ghostAction}<BannerAction variant="ghost">{text.actions[2]}</BannerAction>{/if}
      </BannerActions>
    {/if}
  </Banner>
{/snippet}

{#snippet show()}
  <Button
    variant="ghost"
    size="compact"
    style="visibility: {open ? 'hidden' : 'visible'}; align-self: center"
    onClick={() => (open = true)}
  >
    Show banner
  </Button>
{/snippet}

{#if variant === "fixed"}
  <Page height={280} action={show} {banner} />
{:else}
  <div style="display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 560px" {@attach holdHeight}>
    {@render bars(2)}
    {@render banner()}
    {@render bars(2)}
    {@render show()}
  </div>
{/if}
