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
</script>

<Dialog>
  <DialogTrigger>
    {#snippet child(props)}
      <Button {...props} variant="secondary">New project</Button>
    {/snippet}
  </DialogTrigger>
  <DialogContent>
    <DialogHeader>
      <DialogTitle>Create project</DialogTitle>
      <DialogDescription>A project keeps related files and people together.</DialogDescription>
    </DialogHeader>
    <DialogFooter>
      <DialogClose>
        {#snippet child(props)}
          <Button {...props} variant="ghost">Cancel</Button>
        {/snippet}
      </DialogClose>
      <DialogClose>
        {#snippet child(props)}
          <Button {...props}>Create</Button>
        {/snippet}
      </DialogClose>
    </DialogFooter>
  </DialogContent>
</Dialog>
