<script lang="ts">
  import { addDays, todayDate } from "@zerx-ui/core/date";
  import { Calendar } from "@zerx-ui/svelte";

  const today = todayDate();
</script>

<Calendar mode="range" numberOfMonths={2} defaultValue={{ from: addDays(today, 2), to: addDays(today, 8) }} />
