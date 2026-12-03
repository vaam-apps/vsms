#!/usr/bin/env node
// Page length: no tracked Markdown page over 2,400 words (about a 10-minute
// read), counted as `wc -w` does. Node standard library only. Run by
// .github/workflows/docs.yml from the repository root.
//
// Exempt: changelogs, licences, vendored skills, and the pages below, which
// cannot be split without a code change (see the pull request that added
// this check). A later change may port this check to `cargo xtask`.

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const MAX = 2400;
const DEFERRED = new Set([
  'docs/architecture.md', // .xtask/src/bootstrap_sql.rs reads §2.10 (4,952 words); .xtask/src/parity.rs reads its state diagrams
  'backends/crates/sms-test-support/src/lib.md', // include_str! module doc
  'backends/crates/sms-worker/src/claim.md', // include_str! module doc
  'backends/crates/sms-worker/src/hooks.md', // include_str! module doc
]);
const EXEMPT = /(^|\/)(CHANGELOG|LICEN[CS]E)[^/]*$|^\.(claude|agents)\/skills\//;

const files = execFileSync('git', ['ls-files', '*.md'], { encoding: 'utf8' })
  .split('\n')
  .filter((f) => f && !EXEMPT.test(f) && !DEFERRED.has(f));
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
