<script lang="ts">
  import { Badge, type BadgeColor, type BadgeSize, type BadgeVariant } from "@zerx-ui/svelte";

  let {
    variant = "solid",
    size = "default",
    color = "gray",
    label = "Badge",
  }: { variant?: BadgeVariant; size?: BadgeSize; color?: BadgeColor; label?: string } = $props();
</script>

<Badge {variant} {size} {color}>{label}</Badge>
