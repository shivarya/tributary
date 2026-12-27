// Five streams flow into one river, which ends in a download arrow (assets/brand/_build/brand.mjs).
const STREAMS: [string, string][] = [
  ["#ff7f8f", "M7 8C7 27 32 22 32 40"],
  ["#8b7bff", "M57 8C57 27 32 22 32 40"],
  ["#f2c14e", "M19.5 8C19.5 22 32 22 32 38"],
  ["#46a8ff", "M44.5 8C44.5 22 32 22 32 38"],
  ["#2ed3a9", "M32 8V38"],
];

/** The Tributary mark (assets/brand/logo-mark*.svg). `glass="white"` for dark tiles, `"indigo"` works anywhere. */
export function LogoMark({ size = 22, glass = "white" }: { size?: number; glass?: "white" | "indigo" }) {
  return (
    <svg width={size} height={size} viewBox="0 0 64 64" fill="none" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" className="logo-mark">
      {STREAMS.map(([c, d]) => (
        <path key={c} d={d} stroke={c} strokeWidth="4" />
      ))}
      <path d="M32 34V55M19.5 44L32 56.5L44.5 44" stroke={glass === "white" ? "#fff" : "#6461f2"} strokeWidth="6" />
    </svg>
  );
}

/** Mark on the dark rounded brand tile (reads the same in both themes). */
export function BrandTile({ size = 28 }: { size?: number }) {
  return (
    <span className="brand-tile" style={{ width: size, height: size, borderRadius: size * 0.29 }}>
      <LogoMark size={Math.round(size * 0.78)} />
    </span>
  );
}
