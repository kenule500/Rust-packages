// Runs the signedlink acceptance suite in both feature configurations and
// reports it in a form .sdrive can parse, without inventing any numbers.
const { spawnSync } = require('child_process');
const fs = require('fs');
const path = require('path');

const feature = 'signedlink-0-1-sign-verify-short-code-utm-attribution';
const date = new Date().toISOString().slice(0, 10);
const logPath = path.join('.sdrive', 'reports', 'tests', 'raw', `${feature}-v1-${date}.log`);

const runs = [
  ['default features', ['test', '-p', 'signedlink']],
  ['all features', ['test', '-p', 'signedlink', '--all-features']],
];

let passed = 0;
let failed = 0;
let ignored = 0;
let ok = true;
const acs = new Set();
let log = '';

for (const [label, args] of runs) {
  const result = spawnSync('cargo', args, { shell: true, encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 });
  const output = `${result.stdout || ''}\n${result.stderr || ''}`;
  log += `### ${label}: cargo ${args.join(' ')}\n${output}\n`;
  if (result.status !== 0) ok = false;

  for (const line of (result.stdout || '').split('\n')) {
    const hit = line.match(/^test ac_(\d{3})[a-z0-9_]* \.\.\. ok/);
    if (hit) acs.add(`AC-${hit[1]}`);
  }

  for (const summary of (result.stdout || '').matchAll(/test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored/g)) {
    passed += Number(summary[2]);
    failed += Number(summary[3]);
    ignored += Number(summary[4]);
  }
}

fs.mkdirSync(path.dirname(logPath), { recursive: true });
fs.writeFileSync(logPath, log);

console.log(`Tests: ${passed} passed, ${failed} failed, ${passed + failed} total`);
for (const ac of [...acs].sort()) console.log(`${ac}: covered`);
process.exit(ok && failed === 0 ? 0 : 1);
