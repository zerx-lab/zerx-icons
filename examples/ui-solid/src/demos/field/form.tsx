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
} from "@zerx-ui/solid";
import { createSignal, createUniqueId, For, Show } from "solid-js";

const stages = ["Pre-seed", "Seed", "Series A", "Series B", "Series C+", "Public"];

interface Errors {
  company?: string;
  email?: string;
  agreed?: string;
}

export default function Form() {
  const id = createUniqueId();
  const [company, setCompany] = createSignal("");
  const [email, setEmail] = createSignal("");
  const [agreed, setAgreed] = createSignal(false);
  const [errors, setErrors] = createSignal<Errors>({});
  const [sent, setSent] = createSignal(false);

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const next: Errors = {};
    if (!company().trim()) next.company = "Company is required";
    if (!email().trim()) next.email = "Work email is required";
    else if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email())) next.email = "Enter a valid email address";
    if (!agreed()) next.agreed = "Required to join the event";
    setErrors(next);
    setSent(Object.keys(next).length === 0);
  }

  return (
    <form noValidate onSubmit={submit} style={{ width: "384px", "max-width": "100%" }}>
      <FieldSet>
        <FieldLegend>Request to join</FieldLegend>
        <FieldDescription>We read every request before the event.</FieldDescription>
        <FieldGroup>
          <Field invalid={Boolean(errors().company)}>
            <FieldLabel for={`${id}-company`}>Company *</FieldLabel>
            <Input id={`${id}-company`} value={company()} onValueChange={setCompany} invalid={Boolean(errors().company)} />
            <FieldError>{errors().company}</FieldError>
          </Field>
          <Field invalid={Boolean(errors().email)}>
            <FieldLabel for={`${id}-email`}>Work email address *</FieldLabel>
            <Input
              id={`${id}-email`}
              type="email"
              placeholder="you@company.com"
              value={email()}
              onValueChange={setEmail}
              invalid={Boolean(errors().email)}
            />
            <FieldError>{errors().email}</FieldError>
          </Field>
          <Field>
            <FieldLabel for={`${id}-stage`}>What stage is your company at?</FieldLabel>
            <Select>
              <SelectTrigger id={`${id}-stage`} placeholder="Select an option" style={{ width: "100%" }} />
              <SelectContent>
                <For each={stages}>{(stage) => <SelectItem value={stage} label={stage} />}</For>
              </SelectContent>
            </Select>
          </Field>
          <Field orientation="horizontal" invalid={Boolean(errors().agreed)}>
            <Checkbox
              id={`${id}-agreed`}
              checked={agreed()}
              onCheckedChange={setAgreed}
              invalid={Boolean(errors().agreed)}
            />
            <FieldContent>
              <FieldLabel for={`${id}-agreed`}>I agree to the code of conduct *</FieldLabel>
              <FieldError>{errors().agreed}</FieldError>
            </FieldContent>
          </Field>
          <Field>
            <FieldLabel for={`${id}-more`}>Is there anything else you’d like us to know?</FieldLabel>
            <Textarea id={`${id}-more`} />
          </Field>
        </FieldGroup>
      </FieldSet>
      <Button type="submit" style={{ width: "100%", "margin-top": "24px" }}>
        Request to Join
      </Button>
      <Show when={sent()}>
        <FieldDescription role="status" style={{ "margin-top": "8px", "text-align": "center" }}>
          Request sent.
        </FieldDescription>
      </Show>
    </form>
  );
}
