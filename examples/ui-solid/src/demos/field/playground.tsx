import {
  Field,
  FieldContent,
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
  Input,
  type FieldOrientation,
} from "@zerx-ui/solid";
import { createUniqueId, mergeProps, Show } from "solid-js";

interface Props {
  orientation?: FieldOrientation;
  invalid?: boolean;
}

export default function Playground(input: Props) {
  const props = mergeProps({ orientation: "vertical" as const, invalid: false }, input);
  const id = createUniqueId();
  const Help = () => <FieldDescription>Choose a unique username for your account.</FieldDescription>;
  const Error = () => (
    <Show when={props.invalid}>
      <FieldError>That username is taken</FieldError>
    </Show>
  );

  return (
    <div style={{ width: "448px", "max-width": "100%" }}>
      <FieldGroup>
        <Field orientation={props.orientation} invalid={props.invalid}>
          <Show
            when={props.orientation === "vertical"}
            fallback={
              <>
                <FieldContent>
                  <FieldLabel for={id}>Username</FieldLabel>
                  <Help />
                  <Error />
                </FieldContent>
                <Input id={id} placeholder="ada" invalid={props.invalid} style={{ width: "176px" }} />
              </>
            }
          >
            <FieldLabel for={id}>Username</FieldLabel>
            <Input id={id} placeholder="ada" invalid={props.invalid} />
            <Help />
            <Error />
          </Show>
        </Field>
      </FieldGroup>
    </div>
  );
}
