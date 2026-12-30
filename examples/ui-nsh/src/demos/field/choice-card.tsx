import { View } from "nsh";
import { Checkbox, Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldTitle } from "zerx-ui-nsh";

const options = [
  { value: "kubernetes", title: "Kubernetes", description: "Run GPU workloads on a K8s cluster.", checked: true },
  { value: "vm", title: "Virtual machine", description: "Access a cluster to run GPU workloads.", checked: false },
];

export default function ChoiceCard() {
  return (
    <View class="w-96 max-w-full">
      <FieldGroup>
        {options.map((option) => (
          <FieldLabel htmlFor={`field-choice-${option.value}`}>
            <Field orientation="horizontal">
              <FieldContent>
                <FieldTitle>{option.title}</FieldTitle>
                <FieldDescription>{option.description}</FieldDescription>
              </FieldContent>
              <Checkbox id={`field-choice-${option.value}`} defaultChecked={option.checked} />
            </Field>
          </FieldLabel>
        ))}
      </FieldGroup>
    </View>
  );
}
