// Where `sdrive verify` looks for code, and how it names what it finds.
//
// The scanner used to know exactly one answer: sixteen conventional folders under
// the project root, with every candidate named relative to that root. A feature
// implemented in a sibling checkout (the docs site lives in ../SpecDrive-docs,
// which CON-107 keeps out of this package) and a plan that names a root-level
// file such as `build.rs` or `README.md` were therefore invisible - reported
// missing not because the code was absent but because the scanner never looked.
//
// These helpers turn the scan into a list of bases. A base is a directory with
// its own naming space: the project root keeps today's conventional roots and
// names, and a declared root names its files relative to itself. Everything here
// is pure apart from reading the tree, so tests exercise it directly.

const fs = require("fs");
const path = require("path");

const CANDIDATE_ROOTS = [
  "src",
  "app",
  "lib",
  "pages",
  "server",
  "internal",
  "cmd",
  "pkg",
  "api",
  "apps",
  "packages",
  "crates",
  "components",
  "messages",
  "locales",
  "i18n",
  "content"
];

const IGNORED_DIRS = new Set([
  "node_modules",
  ".git",
  "dist",
  "build",
  ".next",
  ".expo",
  ".turbo",
  "coverage",
  "out",
  ".sdrive",
  ".cache",
  "vendor"
]);

const CODE_EXTENSIONS = [
  ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs",
  ".py", ".go", ".rs", ".dart", ".java", ".kt",
  ".rb", ".php", ".cs", ".swift",
  ".css", ".scss", ".json",
  // Manifests and docs that a plan legitimately declares as `modify` components. They
  // are not source, but "this feature changed Cargo.toml / README.md" is a real,
  // checkable claim, and reporting it as missing because of its extension is wrong.
  ".toml", ".md", ".yml", ".yaml"
];

// Config files that are never feature components, even though they are JSON.
const IGNORED_FILES = new Set([
  "package.json",
  "package-lock.json",
  "tsconfig.json",
  "jsconfig.json",
  "components.json",
  "vercel.json",
  "next.config.json",
  "eslint.json",
  ".eslintrc.json",
  ".prettierrc.json"
]);

// Plan names and report names are slash-separated on every platform. A plan written
// on Windows may carry `..\\SpecDrive-docs`; a report always says `../SpecDrive-docs`.
function normalizeName(value) {
  return String(value == null ? "" : value)
  .trim()
  .replace(/\\/g, "/")
  .replace(/\/{2,}/g, "/")
  .replace(/\/+$/, "")
  .replace(/^\.\//, "");
}

function isAbsoluteEntry(value) {
  return path.isAbsolute(value) || /^[A-Za-z]:/.test(value) || /^[\\/]/.test(value);
}

// Resolve `architecture.implementationRoots` against the project root.
//
// A root that cannot be used is an error, never a silent skip: reporting a plan
// verified against a tree that was never read is the failure this feature exists
// to remove. A root equal to the project root is dropped instead, because the
// conventional scan already covers it and walking it again would pull every
// folder - including this repository's own tests - into the report.
function resolveDeclaredRoots(projectRoot, entries) {
  const rootAbs = path.resolve(projectRoot);
  const roots = [];
  const errors = [];
  const seen = new Set();

  for (const entry of entries || []) {
  const declared = String(entry == null ? "" : entry).trim();
  const name = normalizeName(declared);

  if (!name) {
  errors.push({ declared: declared || "(empty)", reason: "empty path" });
  continue;
  }

  if (isAbsoluteEntry(declared)) {
  errors.push({ declared, reason: "absolute path" });
  continue;
  }

  const abs = path.resolve(rootAbs, name);
  let stat = null;

  try {
  stat = fs.statSync(abs);
  } catch (error) {
  errors.push({ declared, reason: "does not exist" });
  continue;
  }

  if (!stat.isDirectory()) {
  errors.push({ declared, reason: "not a directory" });
  continue;
  }

  try {
  fs.readdirSync(abs);
  } catch (error) {
  errors.push({ declared, reason: "not readable" });
  continue;
  }

  if (abs === rootAbs) continue;
  if (seen.has(abs)) continue;

  // A root nested inside one already accepted would name the same real files
  // twice under two different names. The outer root already covers them.
  if (roots.some((root) => abs.startsWith(root.abs + path.sep))) continue;

  seen.add(abs);
  roots.push({ declared, name, abs });
  }

  return { roots, errors };
}

// Walk a directory recursively, honouring the same ignored names and extension
// filter the conventional scan uses. Symbolic links are never followed: the walk
// must terminate on a link cycle instead of hanging the run.
function walkRoot(absRoot, options) {
  const settings = options || {};
  const ignoredDirs = settings.ignoredDirs || IGNORED_DIRS;
  const ignoredFiles = settings.ignoredFiles || IGNORED_FILES;
  const extensions = settings.extensions || CODE_EXTENSIONS;
  const files = [];

  const visit = (dir) => {
  let entries = [];

  try {
  entries = fs.readdirSync(dir, { withFileTypes: true });
  } catch (error) {
  return;
  }

  for (const entry of entries) {
  if (ignoredDirs.has(entry.name)) continue;
  if (ignoredFiles.has(entry.name)) continue;

  const fullPath = path.join(dir, entry.name);

  if (entry.isSymbolicLink()) continue;

  if (entry.isDirectory()) {
  visit(fullPath);
  continue;
  }

  if (extensions.some((ext) => entry.name.endsWith(ext))) files.push(fullPath);
  }
  };

  visit(absRoot);

  return files;
}

// Does this name point at something real, and at what?
//
// Bases are tried in order - the project root first, then each declared root -
// so an ordinary plan keeps resolving exactly as it did, and only a name the
// conventional scan could never see reaches a declared root.
function resolveExistingPath(bases, name) {
  const normalized = normalizeName(name);

  if (!normalized) return null;

  for (const base of bases || []) {
  const baseAbs = path.resolve(typeof base === "string" ? base : base.abs);
  const abs = path.resolve(baseAbs, normalized);
  let stat = null;

  try {
  stat = fs.statSync(abs);
  } catch (error) {
  continue;
  }

  const relative = path.relative(baseAbs, abs).replace(/\\/g, "/") || normalized;

  if (stat.isFile()) return { kind: "file", abs, base: baseAbs, name: relative };
  if (stat.isDirectory()) return { kind: "directory", abs, base: baseAbs, name: relative };
  }

  return null;
}

// A component naming a directory is a claim about the whole folder: it matches
// only when every scanned file beneath it, in the same base, is named by another
// component. Otherwise it is missing and the report names what was not declared.
//
// Without this rule `content/` would be a one-word way to pass a plan whose pages
// do not exist; with it, a folder component is a page-inventory assertion.
function directoryFullyDeclared(options) {
  const settings = options || {};
  const base = path.resolve(typeof settings.base === "string" ? settings.base : settings.base.abs);
  const prefix = normalizeName(settings.name).replace(/\/+$/, "") + "/";
  const declaredNames =
  settings.declaredNames instanceof Set
  ? settings.declaredNames
  : new Set(settings.declaredNames || []);
  const offenders = [];

  for (const entry of settings.entries || []) {
  const entryBase = path.resolve(typeof entry.base === "string" ? entry.base : entry.base.abs);

  if (entryBase !== base) continue;

  const entryName = normalizeName(entry.name);

  if (!entryName.startsWith(prefix)) continue;
  if (declaredNames.has(entryName)) continue;

  offenders.push(entryName);
  }

  return { declared: offenders.length === 0, offenders };
}

module.exports = {
  CANDIDATE_ROOTS,
  IGNORED_DIRS,
  IGNORED_FILES,
  CODE_EXTENSIONS,
  normalizeName,
  resolveDeclaredRoots,
  walkRoot,
  resolveExistingPath,
  directoryFullyDeclared
};
