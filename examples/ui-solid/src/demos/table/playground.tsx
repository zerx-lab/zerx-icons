import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow, type TableSize } from "@zerx-ui/solid";
import { For } from "solid-js";

const invoices = [
  { id: "INV-001", customer: "Northwind", status: "Paid", amount: "$1,250.00" },
  { id: "INV-002", customer: "Initech", status: "Pending", amount: "$420.00" },
  { id: "INV-003", customer: "Umbrella", status: "Paid", amount: "$2,310.00" },
  { id: "INV-004", customer: "Stark Industries", status: "Overdue", amount: "$980.00" },
];

export default function Playground(props: { size?: TableSize }) {
  return (
    <Table size={props.size ?? "default"}>
      <TableHeader>
        <TableRow>
          <TableHead>Invoice</TableHead>
          <TableHead>Customer</TableHead>
          <TableHead>Status</TableHead>
          <TableHead align="end">Amount</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <For each={invoices}>
          {(invoice, index) => (
            <TableRow index={index()}>
              <TableCell>{invoice.id}</TableCell>
              <TableCell>{invoice.customer}</TableCell>
              <TableCell>{invoice.status}</TableCell>
              <TableCell align="end">{invoice.amount}</TableCell>
            </TableRow>
          )}
        </For>
      </TableBody>
    </Table>
  );
}
