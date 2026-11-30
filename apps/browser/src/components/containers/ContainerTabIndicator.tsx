import { View } from "react-native";
import { mix } from "../../lib/color";
import type { ContainerTabIndicator as IndicatorMode } from "../../state/settings/containerTabAppearance";
import { containerDotLayout } from "../sidebar/engineMarkLayout";

export function ContainerTabIndicator({ color, cutoutColor, size, mode = "dots" }: {
  color: string;
  cutoutColor: string;
  size: number;
  mode?: IndicatorMode;
}) {
  const { diameter, right, bottom } = containerDotLayout(size);
  const factor = diameter / 11;
  const coreSize = 7 * factor;
  const innerSize = 9 * factor;
  const dot = color;
  const halo = mix(dot, "#FFFFFF", 0.08);
  const dotStyle = [DOT, { width: coreSize, height: coreSize, borderRadius: coreSize / 2, backgroundColor: dot }];
  return (
    <View pointerEvents="none" accessible={false} style={[CUTOUT, { width: diameter, height: diameter, borderRadius: diameter / 2, right, bottom, backgroundColor: cutoutColor }]}>
      {mode === "halo" ? (
        <>
          <View style={[OUTER_HALO, { width: diameter, height: diameter, borderRadius: diameter / 2, backgroundColor: halo }]} />
          <View style={[INNER_HALO, { width: innerSize, height: innerSize, borderRadius: innerSize / 2, backgroundColor: halo }]} />
          <View style={[DOT, { width: coreSize, height: coreSize, borderRadius: coreSize / 2, backgroundColor: color }]} />
        </>
      ) : null}
      {mode === "pigment" ? (
        <>
          <View style={[PIGMENT_RIM, { width: innerSize, height: innerSize, borderRadius: innerSize / 2, backgroundColor: mix(color, "#FFFFFF", 0.22) }]} />
          <View style={dotStyle} />
          <View style={[PIGMENT_GLINT, { width: 2 * factor, height: 2 * factor, left: 2 * factor, top: 2 * factor, borderRadius: factor }]} />
        </>
      ) : null}
      {mode === "glossy" ? (
        <>
          <View style={[dotStyle, GLOSSY_RIM, { backgroundColor: color, borderWidth: 0.55 * factor }]} />
          <View style={[GLOSSY_GLINT, { width: 3.1 * factor, height: 1.25 * factor, top: 2.2 * factor, left: 2.2 * factor, borderRadius: 2 * factor }]} />
        </>
      ) : null}
      {["dots", "tint"].includes(mode) ? <View style={dotStyle} /> : null}
    </View>
  );
}

const CUTOUT = {
  position: "absolute" as const,
  alignItems: "center" as const,
  justifyContent: "center" as const,
};
const DOT = {};
const OUTER_HALO = { position: "absolute" as const, opacity: 0.12 };
const INNER_HALO = { position: "absolute" as const, opacity: 0.28 };
const PIGMENT_RIM = { position: "absolute" as const, opacity: 0.6 };
const PIGMENT_GLINT = { position: "absolute" as const, backgroundColor: "rgba(255,255,255,0.56)" };
const GLOSSY_RIM = { borderColor: "rgba(255,255,255,0.56)" };
const GLOSSY_GLINT = { position: "absolute" as const, backgroundColor: "rgba(255,255,255,0.88)", transform: [{ rotate: "-28deg" }] };
