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

const sizes = [
  ["sm", "Small", 400],
  ["lg", "Large", 540],
  ["xl", "Extra large", 880],
] as const;
</script>

<template>
  <div style="display: flex; flex-wrap: wrap; gap: 8px">
    <Dialog v-for="[size, label, width] in sizes" :key="size">
      <DialogTrigger as-child>
        <Button variant="tertiary">{{ label }}</Button>
      </DialogTrigger>
      <DialogContent :size="size">
        <DialogHeader>
          <DialogTitle>{{ label }} dialog</DialogTitle>
          <DialogDescription>Up to {{ width }}px wide.</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <DialogClose as-child>
            <Button variant="secondary">Done</Button>
          </DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  </div>
</template>
