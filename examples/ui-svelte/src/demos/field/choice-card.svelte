<script lang="ts">
  import {
    Checkbox,
    Field,
    FieldContent,
    FieldDescription,
    FieldGroup,
    FieldLabel,
    FieldTitle,
  } from "@zerx-ui/svelte";

  const id = $props.id();
  const options = [
    { value: "kubernetes", title: "Kubernetes", description: "Run GPU workloads on a K8s cluster.", checked: true },
    { value: "vm", title: "Virtual machine", description: "Access a cluster to run GPU workloads.", checked: false },
  ];
</script>

<div style="width: 384px; max-width: 100%">
  <FieldGroup>
    {#each options as option (option.value)}
      <FieldLabel for="{id}-{option.value}">
        <Field orientation="horizontal">
          <FieldContent>
            <FieldTitle>{option.title}</FieldTitle>
            <FieldDescription>{option.description}</FieldDescription>
          </FieldContent>
          <Checkbox id="{id}-{option.value}" defaultChecked={option.checked} />
        </Field>
      </FieldLabel>
    {/each}
  </FieldGroup>
</div>
