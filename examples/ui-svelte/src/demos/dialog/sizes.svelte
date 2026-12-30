<script lang="ts">
  import {
    Button,
    Dialog,
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
  } from "@zerx-ui/svelte";

  const sizes = [
    ["sm", "Small", 400],
    ["lg", "Large", 540],
    ["xl", "Extra large", 880],
  ] as const;
</script>

<div style="display: flex; flex-wrap: wrap; gap: 8px">
  {#each sizes as [size, label, width] (size)}
    <Dialog>
      <DialogTrigger>
        {#snippet child(props)}
          <Button {...props} variant="tertiary">{label}</Button>
        {/snippet}
      </DialogTrigger>
      <DialogContent {size}>
        <DialogHeader>
          <DialogTitle>{label} dialog</DialogTitle>
          <DialogDescription>Up to {width}px wide.</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <DialogClose>
            {#snippet child(props)}
              <Button {...props} variant="secondary">Done</Button>
            {/snippet}
          </DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  {/each}
</div>
