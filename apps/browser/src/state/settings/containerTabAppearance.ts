export const CONTAINER_TAB_INDICATORS = ["dot", "line", "engine", "halo", "tint", "pigment", "specular", "adaptive"] as const;
export type ContainerTabIndicator = (typeof CONTAINER_TAB_INDICATORS)[number];

export function containerTabIndicatorKind(containerTabIndicator: ContainerTabIndicator) {
  switch (containerTabIndicator) {
    case "dot": return "dot";
    case "line": return "line";
    case "engine": return "engine";
    case "halo": return "halo";
    case "tint": return "tint";
    case "pigment": return "pigment";
    case "specular": return "specular";
    case "adaptive": return "adaptive";
  }
}
