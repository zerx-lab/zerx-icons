<script lang="ts">
  import { CheckboxGroup, CheckboxItem } from "@zerx-ui/svelte";
</script>

<CheckboxGroup ariaLabel="Notification channels" defaultValue={["email"]}>
  <CheckboxItem value="email" label="Email" />
  <CheckboxItem value="push" label="Push" />
  <CheckboxItem value="sms" label="SMS" />
  <CheckboxItem value="in-app" label="In-app" />
</CheckboxGroup>
