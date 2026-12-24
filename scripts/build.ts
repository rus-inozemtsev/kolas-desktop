/**
 * Builds the pages of the app.
 *
 * - builds the small window
 * - builds the board from the repository of Kolas in the neighboring folder
 * - puts both into the folder that the app contains
 *
 * @see https://bun.sh/docs/bundler/fullstack
 * @see https://bun.sh/docs/runtime/shell
 */
import { join } from "node:path";
import { $ } from "bun";

const ROOT = join(import.meta.dir, "..");
const OUTPUT = join(ROOT, "dist");

/** Project with the board. */
const WEB = join(ROOT, "..", "kolas", "web");

/** Public address of Kolas. */
const site = process.env.KOLAS_URL ?? "https://kolas.plotno.by";

await $`rm -rf ${OUTPUT}`;
await $`bun build ui/index.html --outdir ${join(OUTPUT, "entry")} --minify`.cwd(
  ROOT,
);
await $`bun run build:board`.cwd(WEB).env({ ...process.env, PUBLIC_URL: site });
for (const folder of ["_next", "board"]) {
  await $`cp -R ${join(WEB, "board", folder)} ${OUTPUT}`;
}
await $`find ${join(OUTPUT, "board")} -mindepth 1 -not -name "*.html" -delete`;
