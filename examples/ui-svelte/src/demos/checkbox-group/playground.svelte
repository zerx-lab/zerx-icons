<script lang="ts">
  import { CheckboxGroup, CheckboxItem } from "@zerx-ui/svelte";

  let { size = "default" }: { size?: "default" | "compact" } = $props();
</script>

<CheckboxGroup
  ariaLabel="Notification channels"
  defaultValue={["email"]}
  size={size === "default" ? undefined : size}
>
  <CheckboxItem value="email" label="Email" />
  <CheckboxItem value="push" label="Push" />
  <CheckboxItem value="sms" label="SMS" />
  <CheckboxItem value="in-app" label="In-app" />
</CheckboxGroup>
