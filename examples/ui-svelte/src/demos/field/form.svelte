<script lang="ts">
  import {
    Button,
    Checkbox,
    Field,
    FieldContent,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
    Input,
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    Textarea,
  } from "@zerx-ui/svelte";

  interface Errors {
    company?: string;
    email?: string;
    agreed?: string;
  }

  const id = $props.id();
  const stages = ["Pre-seed", "Seed", "Series A", "Series B", "Series C+", "Public"];
  let company = $state("");
  let email = $state("");
  let agreed = $state(false);
  let errors = $state<Errors>({});
  let sent = $state(false);

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const next: Errors = {};
    if (!company.trim()) next.company = "Company is required";
    if (!email.trim()) next.email = "Work email is required";
    else if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) next.email = "Enter a valid email address";
    if (!agreed) next.agreed = "Required to join the event";
    errors = next;
    sent = Object.keys(next).length === 0;
  }
</script>

<form novalidate onsubmit={submit} style="width: 384px; max-width: 100%">
  <FieldSet>
    <FieldLegend>Request to join</FieldLegend>
    <FieldDescription>We read every request before the event.</FieldDescription>
    <FieldGroup>
      <Field invalid={Boolean(errors.company)}>
        <FieldLabel for="{id}-company">Company *</FieldLabel>
        <Input id="{id}-company" bind:value={company} invalid={Boolean(errors.company)} />
        {#if errors.company}<FieldError>{errors.company}</FieldError>{/if}
      </Field>
      <Field invalid={Boolean(errors.email)}>
        <FieldLabel for="{id}-email">Work email address *</FieldLabel>
        <Input
          id="{id}-email"
          type="email"
          placeholder="you@company.com"
          bind:value={email}
          invalid={Boolean(errors.email)}
        />
        {#if errors.email}<FieldError>{errors.email}</FieldError>{/if}
      </Field>
      <Field>
        <FieldLabel for="{id}-stage">What stage is your company at?</FieldLabel>
        <Select>
          <SelectTrigger id="{id}-stage" placeholder="Select an option" style="width: 100%" />
          <SelectContent>
            {#each stages as stage (stage)}
              <SelectItem value={stage} label={stage} />
            {/each}
          </SelectContent>
        </Select>
      </Field>
      <Field orientation="horizontal" invalid={Boolean(errors.agreed)}>
        <Checkbox id="{id}-agreed" bind:checked={agreed} invalid={Boolean(errors.agreed)} />
        <FieldContent>
          <FieldLabel for="{id}-agreed">I agree to the code of conduct *</FieldLabel>
          {#if errors.agreed}<FieldError>{errors.agreed}</FieldError>{/if}
        </FieldContent>
      </Field>
      <Field>
        <FieldLabel for="{id}-more">Is there anything else you’d like us to know?</FieldLabel>
        <Textarea id="{id}-more" />
      </Field>
    </FieldGroup>
  </FieldSet>
  <Button type="submit" style="width: 100%; margin-top: 24px">Request to Join</Button>
  {#if sent}
    <FieldDescription role="status" style="margin-top: 8px; text-align: center">Request sent.</FieldDescription>
  {/if}
</form>
