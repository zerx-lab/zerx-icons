import { Checkbox, Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldTitle } from "@zerx-ui/solid";
import { createUniqueId, For } from "solid-js";

const options = [
  { value: "kubernetes", title: "Kubernetes", description: "Run GPU workloads on a K8s cluster.", checked: true },
  { value: "vm", title: "Virtual machine", description: "Access a cluster to run GPU workloads.", checked: false },
];

export default function ChoiceCard() {
  const id = createUniqueId();
  return (
    <div style={{ width: "384px", "max-width": "100%" }}>
      <FieldGroup>
        <For each={options}>
          {(option) => (
            <FieldLabel for={`${id}-${option.value}`}>
              <Field orientation="horizontal">
                <FieldContent>
                  <FieldTitle>{option.title}</FieldTitle>
                  <FieldDescription>{option.description}</FieldDescription>
                </FieldContent>
                <Checkbox id={`${id}-${option.value}`} defaultChecked={option.checked} />
              </Field>
            </FieldLabel>
          )}
        </For>
      </FieldGroup>
    </div>
  );
}
