<script lang="ts">
  import { todayDate } from "@zerx-ui/core/date";
  import { Calendar } from "@zerx-ui/svelte";
</script>

<Calendar defaultValue={todayDate()} />
