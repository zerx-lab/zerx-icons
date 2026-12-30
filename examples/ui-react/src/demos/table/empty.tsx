import { Button, Table, TableBody, TableEmpty, TableHead, TableHeader, TableRow } from "@zerx-ui/react";

export default function Empty() {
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
        <TableEmpty
          columns={3}
          title="No members yet"
          description="People you invite show up here."
          action={
            <Button variant="tertiary" size="compact">
              Invite member
            </Button>
          }
        />
      </TableBody>
    </Table>
  );
}
