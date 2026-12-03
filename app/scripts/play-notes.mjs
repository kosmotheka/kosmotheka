// The «What's new» text of a version for Google Play, from its section in docs/publicacion/novedades.md: the
// `- es-ES: …` and `- en-US: …` lines the maintainer approves before tagging. Play takes at most 500 characters per
// language.
// Usage: node scripts/play-notes.mjs <version> [folder]
// Without a folder it only checks; with one it writes `whatsnew-es-ES` and `whatsnew-en-US` there, as the upload
// action reads them.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const MAX = 500;
const LANGUAGES = ["es-ES", "en-US"];
const [version, folder] = process.argv.slice(2);

const fail = (message) => {
  console.error(`play-notes: ${message}`);
  process.exit(1);
};

if (!version) fail("usage: node scripts/play-notes.mjs <version> [folder]");

const file = readFileSync(new URL("../../docs/publicacion/novedades.md", import.meta.url), "utf8");
const lines = file.split("\n");
const start = lines.findIndex((line) => line === `## ${version}` || line.startsWith(`## ${version} `));
if (start === -1) fail(`no «## ${version}» section in docs/publicacion/novedades.md`);
const end = lines.findIndex((line, index) => index > start && line.startsWith("## "));
const section = lines.slice(start + 1, end === -1 ? undefined : end);

const notes = {};
for (const language of LANGUAGES) {
  const prefix = `- ${language}: `;
  const found = section.filter((line) => line.startsWith(prefix));
  if (found.length !== 1) {
    fail(`the ${version} section needs exactly one «${prefix.trim()}» line, it has ${found.length}`);
  }
  const text = found[0].slice(prefix.length).trim();
  // Characters as people count them, not UTF-16 units.
  const length = [...text].length;
  if (length === 0 || length > MAX) {
    fail(`the ${language} text of ${version} has ${length} characters; Google Play takes 1 to ${MAX}`);
  }
  notes[language] = text;
}

if (folder) {
  mkdirSync(folder, { recursive: true });
  for (const [language, text] of Object.entries(notes)) {
    writeFileSync(join(folder, `whatsnew-${language}`), text);
  }
}
console.log(
  `play-notes: ${version} ready (${LANGUAGES.map((l) => `${l} ${[...notes[l]].length}`).join(", ")})`,
);
