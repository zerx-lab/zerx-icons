import { Badge, badgeColors } from "@zerx-ui/react";

export default function Colors() {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 12, width: "100%", maxWidth: 560 }}>
      {(["solid", "dot"] as const).map((variant) => (
        <div key={variant} style={{ display: "flex", flexWrap: "wrap", justifyContent: "center", gap: 8 }}>
          {badgeColors.map((color) => (
            <Badge key={color} variant={variant} color={color}>
              {color.charAt(0).toUpperCase() + color.slice(1)}
            </Badge>
          ))}
        </div>
      ))}
    </div>
  );
}
