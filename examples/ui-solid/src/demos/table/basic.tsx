import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@zerx-ui/solid";
import { For } from "solid-js";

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
        <For each={members}>
          {(member, index) => (
            <TableRow index={index()}>
              <TableCell>{member.name}</TableCell>
              <TableCell>{member.role}</TableCell>
              <TableCell>{member.status}</TableCell>
            </TableRow>
          )}
        </For>
      </TableBody>
    </Table>
  );
}
