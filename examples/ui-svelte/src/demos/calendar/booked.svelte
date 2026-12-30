<script lang="ts">
  import { addDays, todayDate } from "@zerx-ui/core/date";
  import { Calendar } from "@zerx-ui/svelte";

  const today = todayDate();
  const booked = [4, 5, 6, 12, 19, 20].map((offset) => addDays(today, offset));
</script>

<Calendar mode="range" {booked} disabled={{ before: today }} />
