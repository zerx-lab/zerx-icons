<script lang="ts">
  import {
    Field,
    FieldContent,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    Input,
    type FieldOrientation,
  } from "@zerx-ui/svelte";

  let { orientation = "vertical", invalid = false }: { orientation?: FieldOrientation; invalid?: boolean } = $props();

  const id = $props.id();
</script>

{#snippet help()}
  <FieldDescription>Choose a unique username for your account.</FieldDescription>
  {#if invalid}<FieldError>That username is taken</FieldError>{/if}
{/snippet}

<div style="width: 448px; max-width: 100%">
  <FieldGroup>
    <Field {orientation} {invalid}>
      {#if orientation === "vertical"}
        <FieldLabel for={id}>Username</FieldLabel>
        <Input {id} placeholder="ada" {invalid} />
        {@render help()}
      {:else}
        <FieldContent>
          <FieldLabel for={id}>Username</FieldLabel>
          {@render help()}
        </FieldContent>
        <Input {id} placeholder="ada" {invalid} style="width: 176px" />
      {/if}
    </Field>
  </FieldGroup>
</div>
