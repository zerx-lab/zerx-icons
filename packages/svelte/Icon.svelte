<script>
  import { attributes, body } from "@zerx-icons/core";

  let { icon, size, label, strokeWidth, ...rest } = $props();
  const id = $props.id();
</script>

<svg {...attributes(icon, { size, label, strokeWidth })} {...rest}>{@html body(icon, id)}</svg>
