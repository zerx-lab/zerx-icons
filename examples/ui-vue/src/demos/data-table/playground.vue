<script setup lang="ts">
import PlaygroundTable from "./_playground-table.vue";

interface Props {
  title?: boolean;
  search?: "column" | "all" | "none";
  filters?: boolean;
  savedViews?: boolean;
  columnsMenu?: boolean;
  newItemButton?: boolean;
  headerIcons?: boolean;
  resizeColumns?: boolean;
  reorderColumns?: boolean;
  stickyLeft?: boolean;
  stickyRight?: boolean;
  rowSelection?: boolean;
  rowActions?: boolean;
  reorderRows?: boolean;
  subRows?: boolean;
  editableCells?: boolean;
  textWrap?: boolean;
  cellAlign?: "auto" | "center" | "top";
  rowHover?: "auto" | "on" | "off";
  pagination?: boolean;
  pageSize?: "10" | "5" | "20" | "50";
  loading?: boolean;
  size?: "default" | "compact";
}

const props = withDefaults(defineProps<Props>(), {
  title: true,
  search: "column",
  filters: true,
  savedViews: true,
  columnsMenu: true,
  newItemButton: false,
  headerIcons: false,
  resizeColumns: true,
  reorderColumns: true,
  stickyLeft: true,
  stickyRight: true,
  rowSelection: true,
  rowActions: true,
  reorderRows: false,
  subRows: false,
  editableCells: false,
  textWrap: false,
  cellAlign: "auto",
  rowHover: "auto",
  pagination: true,
  pageSize: "10",
  loading: false,
  size: "default",
});
</script>

<template>
  <!-- 列定义和每页行数只在挂载时取一次,换了结构就重新挂载。 -->
  <PlaygroundTable :key="`${props.subRows}-${props.pageSize}`" v-bind="props" />
</template>
