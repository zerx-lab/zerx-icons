<script lang="ts">
  import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@zerx-ui/svelte";

  const members = [
    { name: "Ada Lovelace", role: "Engineer", status: "Active" },
    { name: "Grace Hopper", role: "Designer", status: "Invited" },
    { name: "Alan Turing", role: "Product manager", status: "Active" },
  ];
</script>

<Table>
  <TableHeader>
    <TableRow>
      <TableHead>Name</TableHead>
      <TableHead>Role</TableHead>
      <TableHead>Status</TableHead>
    </TableRow>
  </TableHeader>
  <TableBody>
    {#each members as member, index (member.name)}
      <TableRow {index}>
        <TableCell>{member.name}</TableCell>
        <TableCell>{member.role}</TableCell>
        <TableCell>{member.status}</TableCell>
      </TableRow>
    {/each}
  </TableBody>
</Table>
