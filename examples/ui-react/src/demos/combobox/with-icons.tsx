import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxList } from "@zerx-ui/react";

function Icon({ d }: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
      <path d={d} />
    </svg>
  );
}

const search = <Icon d="M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20" />;

const sections = [
  { value: "inbox", label: "Inbox", icon: <Icon d="M4 13l3-8h10l3 8v6H4zM4 13h5l1 2h4l1-2h5" /> },
  { value: "projects", label: "Projects", icon: <Icon d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /> },
  { value: "calendar", label: "Calendar", icon: <Icon d="M4 6h16v14H4zM4 10h16M8 4v4M16 4v4" /> },
  { value: "members", label: "Members", icon: <Icon d="M12 5a3.5 3.5 0 1 1 0 7a3.5 3.5 0 1 1 0-7zM5 20a7 7 0 0 1 14 0" /> },
  { value: "billing", label: "Billing", icon: <Icon d="M3 6h18v12H3zM3 10h18M7 15h4" /> },
];

export default function WithIcons() {
  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 328 }}>
      <Combobox items={sections}>
        <ComboboxInput aria-label="Section" icon={search} placeholder="Jump to…" style={{ width: 240 }} />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No section found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </div>
  );
}
