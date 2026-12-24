/**
 * Generates the icons of the app from the "Kolas" ornament.
 *
 * - draws the app icon and a simpler tray icon
 * - converts both pictures to the formats that Tauri needs
 *
 * @see https://v2.tauri.app/develop/icons/
 * @see https://tailwindcss.com/docs/colors
 * @see https://bun.sh/docs/runtime/shell
 * @see https://bun.sh/docs/runtime/file-io
 */
import { $ } from "bun";

const ICONS_DIR = "src-tauri/icons";

/** Background of the app icon, amber-400 of the Tailwind palette. */
const BACKGROUND = "#ffb900";

/** Colour of the crosses of the app icon, red-800 of the Tailwind palette. */
const MARK = "#9f0712";

/** Rows of the app icon: "X" is a cross, "." is an empty cell. */
const APP_ROWS = [
  "X.X.X.X.X",
  ".X.X.X.X.",
  "..X.X.X..",
  "...XXX...",
  "..XXXXX..",
  "...XXX...",
  "..X.X.X..",
  ".X..X..X.",
  "X...X...X",
];

/** Rows of the tray icon. It has fewer crosses, because it is small. */
const TRAY_ROWS = [
  "X.X.X.X",
  ".X.X.X.",
  "..XXX..",
  "...X...",
  "..XXX..",
  ".X.X.X.",
  "X..X..X",
];

/** Position, size and line width of a drawing made of crosses. */
interface Stitch {
  left: number;
  top: number;
  step: number;
  size: number;
}

/** Builds the path of all crosses of a drawing. */
function drawRows(rows: string[], { left, top, step, size }: Stitch): string {
  return rows
    .flatMap((row, y) =>
      [...row].map((cell, x) =>
        cell === "X"
          ? `M${left + x * step} ${top + y * step}l${size} ${size}m0 ${-size}l${-size} ${size}`
          : "",
      ),
    )
    .join("");
}

const appPath = drawRows(APP_ROWS, { left: 188, top: 188, step: 75, size: 48 });
const appIcon = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><rect x="100" y="100" width="824" height="824" rx="185" fill="${BACKGROUND}"/><path d="${appPath}" stroke="${MARK}" stroke-width="22" stroke-linecap="round" fill="none"/></svg>`;

const trayPath = drawRows(TRAY_ROWS, { left: 2, top: 2, step: 6, size: 4 });
const trayIcon = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 44 44"><path d="${trayPath}" stroke="#000" stroke-width="2" stroke-linecap="round" fill="none"/></svg>`;

await Bun.write(`${ICONS_DIR}/icon.svg`, appIcon);
await Bun.write(`${ICONS_DIR}/tray.svg`, trayIcon);
await $`bun tauri icon ${ICONS_DIR}/icon.svg --output ${ICONS_DIR}`;
await $`bun tauri icon ${ICONS_DIR}/tray.svg --output ${ICONS_DIR} --png 44`;
await $`mv ${ICONS_DIR}/44x44.png ${ICONS_DIR}/tray.png`;
await $`rm -rf ${ICONS_DIR}/android ${ICONS_DIR}/ios`;
