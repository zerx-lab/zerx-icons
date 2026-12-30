<script setup lang="ts">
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
} from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{
    size?: "sm" | "lg" | "xl";
    position?: "center" | "top";
    showCloseButton?: boolean;
    modal?: boolean;
  }>(),
  { size: "sm", position: "center", showCloseButton: true, modal: true },
);
</script>

<template>
  <Dialog :modal="props.modal">
    <DialogTrigger as-child>
      <Button variant="secondary">Open dialog</Button>
    </DialogTrigger>
    <DialogContent :size="props.size" :position="props.position" :show-close-button="props.showCloseButton">
      <DialogHeader>
        <DialogTitle>Invite your team</DialogTitle>
        <DialogDescription>Everyone you invite can view and edit this project.</DialogDescription>
      </DialogHeader>
      <DialogFooter>
        <DialogClose as-child>
          <Button variant="ghost">Cancel</Button>
        </DialogClose>
        <DialogClose as-child>
          <Button>Send invites</Button>
        </DialogClose>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
