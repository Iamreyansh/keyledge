// Collects the licence texts of every Rust crate in the program into licenses/rust-crates.txt.
// Run from the repository root: node tools/licenses.mjs
import { execFileSync } from 'child_process'; import fs from 'fs'; import path from 'path';
const m = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--filter-platform', 'x86_64-pc-windows-msvc'], { cwd: 'app/src-tauri', maxBuffer: 1e9 }));
const node = new Map(m.resolve.nodes.map(n => [n.id, n])), need = new Set, walk = id => { if (need.has(id)) return; need.add(id); node.get(id).deps.filter(d => d.dep_kinds.some(k => k.kind === null)).forEach(d => walk(d.pkg)); }; walk(m.resolve.root);
const texts = new Map, none = [];
for (const p of m.packages.filter(p => need.has(p.id) && p.id !== m.resolve.root).sort((a, b) => a.name.localeCompare(b.name))) {
  const dir = path.dirname(p.manifest_path), files = fs.readdirSync(dir).filter(f => /^(licen[cs]e|copying|notice|copyright|unlicense)/i.test(f) && fs.statSync(path.join(dir, f)).isFile()), who = `${p.name} ${p.version} (${p.license})`;
  if (!files.length) none.push(`${who} ${p.repository || ''}`);
  for (const f of files) { const t = fs.readFileSync(path.join(dir, f), 'utf8').replace(/\r/g, '').trim(); texts.set(t, [...(texts.get(t) || []), who]); }
}
fs.writeFileSync('licenses/rust-crates.txt', `Rust crates in Keyledge and their licences.\n\n${[...texts].map(([t, w]) => `${'='.repeat(70)}\n${[...new Set(w)].join('\n')}\n${'-'.repeat(70)}\n${t}\n`).join('\n')}\n${'='.repeat(70)}\nThese crates name their licence but ship no text:\n${none.join('\n')}\n`);
console.log(`${need.size - 1} crates, ${texts.size} different texts, ${none.length} without a text`);
