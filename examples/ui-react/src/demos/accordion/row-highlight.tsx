import { AccordionContent, AccordionGroup, AccordionItem, AccordionTrigger } from "@zerx-ui/react";

export default function RowHighlight() {
  return (
    <AccordionGroup highlight="trigger" defaultValue="invoices">
      <AccordionItem value="invoices">
        <AccordionTrigger>Invoices</AccordionTrigger>
        <AccordionContent>Sent on the first of each month to the billing address on file.</AccordionContent>
      </AccordionItem>
      <AccordionItem value="payments">
        <AccordionTrigger>Payment methods</AccordionTrigger>
        <AccordionContent>Cards and bank transfer. Annual plans can also be paid by purchase order.</AccordionContent>
      </AccordionItem>
      <AccordionItem value="tax">
        <AccordionTrigger>Tax details</AccordionTrigger>
        <AccordionContent>Add a VAT or tax number and it appears on every invoice from then on.</AccordionContent>
      </AccordionItem>
    </AccordionGroup>
  );
}
