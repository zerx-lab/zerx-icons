import { View } from "nsh";
import { Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, Input } from "zerx-ui-nsh";

interface Props {
  orientation?: "vertical" | "horizontal" | "responsive";
  invalid?: boolean;
}

export default function Playground(props: Props) {
  const orientation = () => props.orientation ?? "vertical";
  const invalid = () => props.invalid ?? false;
  const notes = () => (
    <>
      <FieldDescription>Choose a unique username for your account.</FieldDescription>
      <If when={invalid()}>
        <FieldError>That username is taken</FieldError>
      </If>
    </>
  );
  const input = () => <Input id="field-playground-username" placeholder="ada" invalid={invalid()} />;
  return (
    <View class="w-[448px] max-w-full">
      <FieldGroup>
        <Field orientation={orientation()} invalid={invalid()}>
          <If
            when={orientation() === "vertical"}
            else={
              <>
                <FieldContent>
                  <FieldLabel htmlFor="field-playground-username">Username</FieldLabel>
                  {notes()}
                </FieldContent>
                <View class="w-44">{input()}</View>
              </>
            }
          >
            <FieldLabel htmlFor="field-playground-username">Username</FieldLabel>
            {input()}
            {notes()}
          </If>
        </Field>
      </FieldGroup>
    </View>
  );
}
