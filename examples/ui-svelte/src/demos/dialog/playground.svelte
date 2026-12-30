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
    type DialogPosition,
    type DialogSize,
  } from "@zerx-ui/svelte";

  let {
    size = "sm",
    position = "center",
    showCloseButton = true,
    modal = true,
  }: { size?: DialogSize; position?: DialogPosition; showCloseButton?: boolean; modal?: boolean } = $props();
</script>

<Dialog {modal}>
  <DialogTrigger>
    {#snippet child(props)}
      <Button {...props} variant="secondary">Open dialog</Button>
    {/snippet}
  </DialogTrigger>
  <DialogContent {size} {position} {showCloseButton}>
    <DialogHeader>
      <DialogTitle>Invite your team</DialogTitle>
      <DialogDescription>Everyone you invite can view and edit this project.</DialogDescription>
    </DialogHeader>
    <DialogFooter>
      <DialogClose>
        {#snippet child(props)}
          <Button {...props} variant="ghost">Cancel</Button>
        {/snippet}
      </DialogClose>
      <DialogClose>
        {#snippet child(props)}
          <Button {...props}>Send invites</Button>
        {/snippet}
      </DialogClose>
    </DialogFooter>
  </DialogContent>
</Dialog>
