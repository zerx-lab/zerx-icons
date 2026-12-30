import { Checkbox, Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldTitle } from "@zerx-ui/react";
import { useId } from "react";

const options = [
  { value: "kubernetes", title: "Kubernetes", description: "Run GPU workloads on a K8s cluster.", checked: true },
  { value: "vm", title: "Virtual machine", description: "Access a cluster to run GPU workloads.", checked: false },
];

export default function ChoiceCard() {
  const id = useId();
  return (
    <div style={{ width: 384, maxWidth: "100%" }}>
      <FieldGroup>
        {options.map((option) => (
          <FieldLabel key={option.value} htmlFor={`${id}-${option.value}`}>
            <Field orientation="horizontal">
              <FieldContent>
                <FieldTitle>{option.title}</FieldTitle>
                <FieldDescription>{option.description}</FieldDescription>
              </FieldContent>
              <Checkbox id={`${id}-${option.value}`} defaultChecked={option.checked} />
            </Field>
          </FieldLabel>
        ))}
      </FieldGroup>
    </div>
  );
}
