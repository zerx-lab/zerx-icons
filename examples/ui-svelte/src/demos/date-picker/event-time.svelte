<script lang="ts">
  import { todayDate } from "@zerx-ui/core/date";
  import { DatePicker } from "@zerx-ui/svelte";
</script>

<DatePicker
  variant="ghost"
  ariaLabel="Event"
  defaultValue={todayDate()}
  defaultTimeRange={{ start: "11:00", end: "12:45" }}
/>
