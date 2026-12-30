import { type Size, Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "zerx-ui-nsh";

const invoices = [
  { id: "INV-001", customer: "Northwind", status: "Paid", amount: "$1,250.00" },
  { id: "INV-002", customer: "Initech", status: "Pending", amount: "$420.00" },
  { id: "INV-003", customer: "Umbrella", status: "Paid", amount: "$2,310.00" },
  { id: "INV-004", customer: "Stark Industries", status: "Overdue", amount: "$980.00" },
];

export default function Playground(props: { size?: Size }) {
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
        {invoices.map((invoice, index) => (
          <TableRow index={index}>
            <TableCell>{invoice.id}</TableCell>
            <TableCell>{invoice.customer}</TableCell>
            <TableCell>{invoice.status}</TableCell>
            <TableCell align="end">{invoice.amount}</TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
