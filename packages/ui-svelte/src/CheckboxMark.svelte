<!-- 方框里的勾与横线,CheckboxItem 的方框用同一份。 -->
<script lang="ts">
  import { checkboxCheckPath, checkboxDashPath } from "@zerx-ui/core/checkbox";
</script>

<svg
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="2"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path data-part="check" d={checkboxCheckPath} pathLength="1" />
  <path data-part="dash" d={checkboxDashPath} pathLength="1" />
</svg>
