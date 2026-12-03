#!/usr/bin/env node
// Page length: no tracked Markdown page over 2,400 words (about a 10-minute
// read), counted as `wc -w` does. Node standard library only. Run by
// .github/workflows/docs.yml from the repository root.
//
// Exempt: changelogs, licences and vendored skills. A later change may port
// this check to `cargo xtask`.

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const MAX = 2400;
const EXEMPT = /(^|\/)(CHANGELOG|LICEN[CS]E)[^/]*$|^\.(claude|agents)\/skills\//;

const files = execFileSync('git', ['ls-files', '*.md'], { encoding: 'utf8' })
  .split('\n')
  .filter((f) => f && !EXEMPT.test(f));
let over = 0;
for (const f of files) {
  const words = readFileSync(f, 'utf8').split(/\s+/).filter(Boolean).length;
  if (words > MAX) {
    console.log(`${f}: ${words} words, over ${MAX}: split it by topic`);
    over++;
  }
}
console.log(`page-length: ${files.length} pages checked, ${over} over ${MAX} words`);
process.exit(over ? 1 : 0);
