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
} from "@zerx-ui/react";
import { useId, useState, type FormEvent } from "react";

const stages = ["Pre-seed", "Seed", "Series A", "Series B", "Series C+", "Public"];

interface Errors {
  company?: string;
  email?: string;
  agreed?: string;
}

export default function Form() {
  const id = useId();
  const [company, setCompany] = useState("");
  const [email, setEmail] = useState("");
  const [agreed, setAgreed] = useState(false);
  const [errors, setErrors] = useState<Errors>({});
  const [sent, setSent] = useState(false);

  function submit(event: FormEvent) {
    event.preventDefault();
    const next: Errors = {};
    if (!company.trim()) next.company = "Company is required";
    if (!email.trim()) next.email = "Work email is required";
    else if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) next.email = "Enter a valid email address";
    if (!agreed) next.agreed = "Required to join the event";
    setErrors(next);
    setSent(Object.keys(next).length === 0);
  }

  return (
    <form noValidate onSubmit={submit} style={{ width: 384, maxWidth: "100%" }}>
      <FieldSet>
        <FieldLegend>Request to join</FieldLegend>
        <FieldDescription>We read every request before the event.</FieldDescription>
        <FieldGroup>
          <Field invalid={Boolean(errors.company)}>
            <FieldLabel htmlFor={`${id}-company`}>Company *</FieldLabel>
            <Input id={`${id}-company`} value={company} onValueChange={setCompany} invalid={Boolean(errors.company)} />
            <FieldError>{errors.company}</FieldError>
          </Field>
          <Field invalid={Boolean(errors.email)}>
            <FieldLabel htmlFor={`${id}-email`}>Work email address *</FieldLabel>
            <Input
              id={`${id}-email`}
              type="email"
              placeholder="you@company.com"
              value={email}
              onValueChange={setEmail}
              invalid={Boolean(errors.email)}
            />
            <FieldError>{errors.email}</FieldError>
          </Field>
          <Field>
            <FieldLabel htmlFor={`${id}-stage`}>What stage is your company at?</FieldLabel>
            <Select>
              <SelectTrigger id={`${id}-stage`} placeholder="Select an option" style={{ width: "100%" }} />
              <SelectContent>
                {stages.map((stage) => (
                  <SelectItem key={stage} value={stage} label={stage} />
                ))}
              </SelectContent>
            </Select>
          </Field>
          <Field orientation="horizontal" invalid={Boolean(errors.agreed)}>
            <Checkbox
              id={`${id}-agreed`}
              checked={agreed}
              onCheckedChange={setAgreed}
              invalid={Boolean(errors.agreed)}
            />
            <FieldContent>
              <FieldLabel htmlFor={`${id}-agreed`}>I agree to the code of conduct *</FieldLabel>
              <FieldError>{errors.agreed}</FieldError>
            </FieldContent>
          </Field>
          <Field>
            <FieldLabel htmlFor={`${id}-more`}>Is there anything else you’d like us to know?</FieldLabel>
            <Textarea id={`${id}-more`} />
          </Field>
        </FieldGroup>
      </FieldSet>
      <Button type="submit" style={{ width: "100%", marginTop: 24 }}>
        Request to Join
      </Button>
      {sent && (
        <FieldDescription role="status" style={{ marginTop: 8, textAlign: "center" }}>
          Request sent.
        </FieldDescription>
      )}
    </form>
  );
}
