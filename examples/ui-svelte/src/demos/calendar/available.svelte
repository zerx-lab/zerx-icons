<script lang="ts">
  import { Calendar } from "@zerx-ui/svelte";

  const weekdays = { dayOfWeek: [1, 2, 3, 4, 5] };
</script>

<Calendar available={weekdays} />
