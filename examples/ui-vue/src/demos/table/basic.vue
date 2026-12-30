<script setup lang="ts">
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@zerx-ui/vue";

const members = [
  { name: "Ada Lovelace", role: "Engineer", status: "Active" },
  { name: "Grace Hopper", role: "Designer", status: "Invited" },
  { name: "Alan Turing", role: "Product manager", status: "Active" },
];
</script>

<template>
  <Table>
    <TableHeader>
      <TableRow>
        <TableHead>Name</TableHead>
        <TableHead>Role</TableHead>
        <TableHead>Status</TableHead>
      </TableRow>
    </TableHeader>
    <TableBody>
      <TableRow v-for="(member, index) in members" :key="member.name" :index="index">
        <TableCell>{{ member.name }}</TableCell>
        <TableCell>{{ member.role }}</TableCell>
        <TableCell>{{ member.status }}</TableCell>
      </TableRow>
    </TableBody>
  </Table>
</template>
