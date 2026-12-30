<script lang="ts">
  import { addDays, todayDate } from "@zerx-ui/core/date";
  import { DatePicker } from "@zerx-ui/svelte";

  const today = todayDate();
  const booked = [3, 4, 5, 11, 12].map((offset) => addDays(today, offset));
</script>

<DatePicker
  mode="range"
  ariaLabel="Stay"
  placeholder="Check in → check out"
  {booked}
  disabledDays={{ before: today }}
/>
