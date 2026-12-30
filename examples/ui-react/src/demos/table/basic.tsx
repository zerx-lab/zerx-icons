import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@zerx-ui/react";

const members = [
  { name: "Ada Lovelace", role: "Engineer", status: "Active" },
  { name: "Grace Hopper", role: "Designer", status: "Invited" },
  { name: "Alan Turing", role: "Product manager", status: "Active" },
];

export default function Basic() {
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>Name</TableHead>
          <TableHead>Role</TableHead>
          <TableHead>Status</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {members.map((member, index) => (
          <TableRow key={member.name} index={index}>
            <TableCell>{member.name}</TableCell>
            <TableCell>{member.role}</TableCell>
            <TableCell>{member.status}</TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
