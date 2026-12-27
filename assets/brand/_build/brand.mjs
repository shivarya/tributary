// Generates the Tributary brand SVGs into assets/brand/.
import { writeFileSync, mkdirSync, readFileSync } from "node:fs";
// Run from anywhere: node assets/brand/_build/brand.mjs
import { join, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const OUT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
mkdirSync(join(OUT, "tray"), { recursive: true });
const wm = JSON.parse(readFileSync(new URL("./wordmark.json", import.meta.url)));
const svg = (vb, body, w, h) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}"${w ? ` width="${w}" height="${h}"` : ""} fill="none">\n${body}\n</svg>\n`;

// ---- shared 64-grid geometry --------------------------------------------
// Five streams flow into one river, which ends in a download arrow.
const STREAMS = [
  ["#ff7f8f", "M7 8C7 27 32 22 32 40"],
  ["#8b7bff", "M57 8C57 27 32 22 32 40"],
  ["#f2c14e", "M19.5 8C19.5 22 32 22 32 38"],
  ["#46a8ff", "M44.5 8C44.5 22 32 22 32 38"],
  ["#2ed3a9", "M32 8V38"],
];
const RIVER = "M32 34V55";
const HEAD = "M19.5 44L32 56.5L44.5 44";
const streams = (w = 4) => STREAMS.map(([c, d]) => `<path d="${d}" stroke="${c}" stroke-width="${w}" stroke-linecap="round"/>`).join("\n  ");
const river = (stroke, w = 6) =>
  `<path d="${RIVER}" stroke="${stroke}" stroke-width="${w}" stroke-linecap="round"/>
  <path d="${HEAD}" stroke="${stroke}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"/>`;

// mark variants -----------------------------------------------------------
function markBody(id, mode) {
  // mode: "universal" (indigo river, works on light & dark) | "onDark" (white river)
  return `${streams()}
  ${river(mode === "onDark" ? "#fff" : "#6461f2")}`;
}

writeFileSync(join(OUT, "logo-mark.svg"), svg("0 0 64 64", `  <title>Tributary</title>\n  ${markBody("m", "universal")}`, 64, 64));
writeFileSync(join(OUT, "logo-mark-on-dark.svg"), svg("0 0 64 64", `  <title>Tributary</title>\n  ${markBody("m", "onDark")}`, 64, 64));
writeFileSync(join(OUT, "logo-mark-mono.svg"), svg("0 0 64 64",
  `  <title>Tributary</title>
  <g stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
  ${STREAMS.map(([, d]) => `<path d="${d}" stroke-width="3"/>`).join("\n  ")}
  <path d="${RIVER}" stroke-width="6"/>
  <path d="${HEAD}" stroke-width="6"/>
  </g>`, 64, 64));

// wordmarks: mark (64) + 24 gap + "Tributary" set at 100px → scale to height 64
function wordmark(ink, mode) {
  const s = 0.46; // 100px font → cap 33.5
  const tx = 64 + 16, ty = 32 + (wm.capHeight * s) / 2;
  const w = Math.ceil(tx + wm.width * s + 2);
  return svg(`0 0 ${w} 64`, `  <title>Tributary</title>\n  ${markBody("w", mode)}\n  <path transform="translate(${tx} ${ty.toFixed(2)}) scale(${s})" fill="${ink}" d="${wm.d}"/>`, w, 64);
}
writeFileSync(join(OUT, "logo-wordmark-dark.svg"), wordmark("#eceef4", "onDark")); // for DARK backgrounds
writeFileSync(join(OUT, "logo-wordmark-light.svg"), wordmark("#111318", "universal")); // for LIGHT backgrounds

// ---- app icon 1024 ------------------------------------------------------
const TILE = { x: 64, y: 64, w: 896, h: 896, r: 206 };
const S = 10.6, TX = 512 - 32 * S, TY = 512 - 32.5 * S;
const appIcon = svg("0 0 1024 1024", `  <title>Tributary</title>
  <defs>
    <clipPath id="tile"><rect x="${TILE.x}" y="${TILE.y}" width="${TILE.w}" height="${TILE.h}" rx="${TILE.r}"/></clipPath>
    <linearGradient id="bg" x1="512" y1="64" x2="512" y2="960" gradientUnits="userSpaceOnUse"><stop stop-color="#262741"/><stop offset=".55" stop-color="#11121c"/><stop offset="1" stop-color="#08090e"/></linearGradient>
    <radialGradient id="glowA" cx="0" cy="0" r="1" gradientUnits="userSpaceOnUse" gradientTransform="translate(250 230) rotate(40) scale(560 460)"><stop stop-color="#7c78ff" stop-opacity=".55"/><stop offset="1" stop-color="#7c78ff" stop-opacity="0"/></radialGradient>
    <radialGradient id="glowB" cx="0" cy="0" r="1" gradientUnits="userSpaceOnUse" gradientTransform="translate(900 820) rotate(-140) scale(520 420)"><stop stop-color="#2fcbe6" stop-opacity=".22"/><stop offset="1" stop-color="#2fcbe6" stop-opacity="0"/></radialGradient>
    <linearGradient id="rim" x1="200" y1="64" x2="824" y2="960" gradientUnits="userSpaceOnUse"><stop stop-color="#fff" stop-opacity=".55"/><stop offset=".3" stop-color="#fff" stop-opacity=".12"/><stop offset=".75" stop-color="#fff" stop-opacity=".04"/><stop offset="1" stop-color="#fff" stop-opacity=".18"/></linearGradient>
    <linearGradient id="sheen" x1="512" y1="64" x2="512" y2="520" gradientUnits="userSpaceOnUse"><stop stop-color="#fff" stop-opacity=".10"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
    <filter id="blur" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="22"/></filter>
    <filter id="shadow" x="-10%" y="-10%" width="120%" height="130%"><feGaussianBlur stdDeviation="18"/></filter>
  </defs>
  <rect x="${TILE.x}" y="${TILE.y + 18}" width="${TILE.w}" height="${TILE.h}" rx="${TILE.r}" fill="#000" opacity=".35" filter="url(#shadow)"/>
  <g clip-path="url(#tile)">
    <rect x="${TILE.x}" y="${TILE.y}" width="${TILE.w}" height="${TILE.h}" fill="url(#bg)"/>
    <rect x="${TILE.x}" y="${TILE.y}" width="${TILE.w}" height="${TILE.h}" fill="url(#glowA)"/>
    <rect x="${TILE.x}" y="${TILE.y}" width="${TILE.w}" height="${TILE.h}" fill="url(#glowB)"/>
    <g transform="translate(${TX} ${TY}) scale(${S})">
      <g filter="url(#blur)" opacity=".5" transform="scale(${1 / S})"><g transform="scale(${S})">${streams(5)}</g></g>
      ${streams(4)}
      ${river("#fff", 6.4)}
    </g>
    <rect x="${TILE.x}" y="${TILE.y}" width="${TILE.w}" height="${TILE.h}" fill="url(#sheen)"/>
  </g>
  <rect x="${TILE.x + 2}" y="${TILE.y + 2}" width="${TILE.w - 4}" height="${TILE.h - 4}" rx="${TILE.r - 2}" stroke="url(#rim)" stroke-width="4"/>`, 1024, 1024);
writeFileSync(join(OUT, "app-icon.svg"), appIcon);

// ---- small app icon (≤ 32 px), 32 grid ----------------------------------
const small = svg("0 0 32 32", `  <title>Tributary</title>
  <defs>
    <linearGradient id="bg" x1="16" y1="1" x2="16" y2="31" gradientUnits="userSpaceOnUse"><stop stop-color="#2c2d4a"/><stop offset="1" stop-color="#0b0c13"/></linearGradient>
    <radialGradient id="gl" cx="0" cy="0" r="1" gradientUnits="userSpaceOnUse" gradientTransform="translate(8 7) scale(18 16)"><stop stop-color="#7c78ff" stop-opacity=".6"/><stop offset="1" stop-color="#7c78ff" stop-opacity="0"/></radialGradient>
    <clipPath id="c"><rect x="1" y="1" width="30" height="30" rx="7.5"/></clipPath>
  </defs>
  <g clip-path="url(#c)">
    <rect x="1" y="1" width="30" height="30" fill="url(#bg)"/>
    <rect x="1" y="1" width="30" height="30" fill="url(#gl)"/>
    <path d="M6.5 5.5C6.5 14 16 11.5 16 20" stroke="#ff7f8f" stroke-width="2.6" stroke-linecap="round"/>
    <path d="M25.5 5.5C25.5 14 16 11.5 16 20" stroke="#8b7bff" stroke-width="2.6" stroke-linecap="round"/>
    <path d="M16 5.5V18" stroke="#2ed3a9" stroke-width="2.6" stroke-linecap="round"/>
    <path d="M16 17V26M9.8 20.4L16 26.6L22.2 20.4" stroke="#fff" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>
  </g>
  <rect x="1.5" y="1.5" width="29" height="29" rx="7" stroke="#fff" stroke-opacity=".16"/>`, 32, 32);
writeFileSync(join(OUT, "app-icon-small.svg"), small);

// ---- tray icons, 16 grid -----------------------------------------------
const TRAY = (c) => `<path d="M2.2 1.6C2.2 6 8 5 8 9.4M13.8 1.6C13.8 6 8 5 8 9.4M8 1.6V13.4M3.9 9.9L8 14L12.1 9.9" stroke="${c}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>`;
const badges = {
  downloading: (fg) => `<path d="M12.5 10.4v4.1M10.9 13l1.6 1.6 1.6-1.6" stroke="${fg}" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>`,
  paused: (fg) => `<path d="M11.6 10.9v3.2M13.4 10.9v3.2" stroke="${fg}" stroke-width="1.3" stroke-linecap="round"/>`,
  error: (fg) => `<path d="M12.5 10.5v2.1" stroke="${fg}" stroke-width="1.4" stroke-linecap="round"/><circle cx="12.5" cy="14.3" r=".8" fill="${fg}"/>`,
};
const palettes = {
  light: { glyph: "#ffffff", downloading: ["#8e8cff", "#0b0c13"], paused: ["#f5b544", "#1a1203"], error: ["#ff6b6b", "#1a0505"] }, // for DARK taskbars
  dark: { glyph: "#1b1d24", downloading: ["#5653ea", "#ffffff"], paused: ["#b26b00", "#ffffff"], error: ["#d0343a", "#ffffff"] },  // for LIGHT taskbars
};
function tray(state, variant) {
  const P = palettes[variant];
  const hasBadge = state !== "idle";
  const glyph = TRAY(P.glyph);
  if (!hasBadge) return svg("0 0 16 16", `  ${glyph}`, 16, 16);
  const [bg, fg] = P[state];
  return svg("0 0 16 16", `  <defs><mask id="cut"><rect width="16" height="16" fill="#fff"/><circle cx="12.5" cy="12.5" r="4.6" fill="#000"/></mask></defs>
  <g mask="url(#cut)">${glyph}</g>
  <circle cx="12.5" cy="12.5" r="3.5" fill="${bg}"/>
  ${badges[state](fg)}`, 16, 16);
}
function trayTemplate(state) {
  const glyph = TRAY("#000");
  if (state === "idle") return svg("0 0 16 16", `  ${glyph}`, 16, 16);
  // badge is solid black with its glyph knocked out to alpha
  const knock = badges[state]("#000");
  return svg("0 0 16 16", `  <defs>
    <mask id="cut"><rect width="16" height="16" fill="#fff"/><circle cx="12.5" cy="12.5" r="4.6" fill="#000"/></mask>
    <mask id="badge"><circle cx="12.5" cy="12.5" r="3.5" fill="#fff"/>${knock}</mask>
  </defs>
  <g mask="url(#cut)">${glyph}</g>
  <rect width="16" height="16" fill="#000" mask="url(#badge)"/>`, 16, 16);
}
for (const st of ["idle", "downloading", "paused", "error"]) {
  for (const v of ["light", "dark"]) writeFileSync(join(OUT, "tray", `tray-${st}-${v}.svg`), tray(st, v));
  writeFileSync(join(OUT, "tray", `tray-${st}-template.svg`), trayTemplate(st));
}
console.log("brand svgs written");
