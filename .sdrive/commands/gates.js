const fs = require("fs");
const path = require("path");
const { execFileSync } = require("child_process");
const { isResolved, resolutionOf, describeResolved } = require("../scripts/lib/resolution");

const projectRoot = process.cwd();

function getWorkflowState() {
  const workflowStatePath = path.join(projectRoot, ".sdrive", "workflow-state.json");

  if (!fs.existsSync(workflowStatePath)) {
    console.error("❌ workflow-state.json not found. Run `sdrive init` first.");
    process.exit(1);
  }

  return JSON.parse(fs.readFileSync(workflowStatePath, "utf8"));
}

function saveWorkflowState(state) {
  const workflowStatePath = path.join(projectRoot, ".sdrive", "workflow-state.json");
  fs.writeFileSync(workflowStatePath, JSON.stringify(state, null, 2));
}

// Gates live on the feature's CURRENT VERSION (`versions[].gates`), never on the
// feature itself. Older builds read `feature.gates`, which does not exist, so
// every gate looked unapproved and `sdrive approve` silently did nothing.
function resolveVersion(feature) {
  if (!feature || !Array.isArray(feature.versions) || feature.versions.length === 0) {
    return null;
  }

  return (
    feature.versions.find((v) => v.id === feature.currentVersion) || feature.versions[0]
  );
}

function findFeature(state, featureName) {
  return (state.features || []).find((f) => f.name === featureName) || null;
}

function getFeature(featureName) {
  return findFeature(getWorkflowState(), featureName);
}

// ---------- GATE STATE: THE ONLY WAY TO READ A GATE ----------
//
// A gate's stored value is a schema detail, not something callers should compare
// themselves. Before these accessors existed, "is this approved?" was open-coded in
// ten places across six files: archive, router, pre-commit, the approve command, and
// two dashboard endpoints. Every copy is a silent break waiting to happen - the day a
// gate record grows a shape (e.g. { status, by, at }) the copies that nobody updated
// start refusing valid approvals without throwing. Read gates through here.

const GATE_APPROVED = "approved";

// Review is deliberately excluded. Delegated approval exists to remove repetitive
// terminal sign-offs for mechanical phases, not to automate the verdict that
// accepts the work.
const DELEGATABLE_GATES = ["specification", "planning", "implementation"];

function approvalPolicy(root = projectRoot) {
  const configPath = path.join(root, ".sdrive", "config.json");
  let config = {};

  try {
    config = JSON.parse(fs.readFileSync(configPath, "utf8"));
  } catch (error) {
    config = {};
  }

  const governance = config.governance || {};
  const mode = governance.approvalMode === "delegated" ? "delegated" : "manual";
  const configured = Array.isArray(governance.delegatedGates)
    ? governance.delegatedGates
    : DELEGATABLE_GATES;
  const gates = configured.filter((gate) => DELEGATABLE_GATES.includes(gate));

  return { mode, gates };
}

function canDelegateGate(root, gate) {
  const policy = approvalPolicy(root);
  return policy.mode === "delegated" && policy.gates.includes(gate);
}

function gateStatusFor(version, gate) {
  if (!version) {
    return "pending";
  }

  return (version.gates && version.gates[gate]) || "pending";
}

function isGateApprovedFor(version, gate) {
  return gateStatusFor(version, gate) === GATE_APPROVED;
}

// "Every recorded gate is approved". Deliberately false when nothing is recorded:
// "no gates yet" is not the same claim as "all gates cleared".
function allGatesApproved(version) {
  const gates = (version && version.gates) || {};
  const names = Object.keys(gates);

  return names.length > 0 && names.every((gate) => gateStatusFor(version, gate) === GATE_APPROVED);
}

function gateStatus(featureName, gate) {
  const feature = getFeature(featureName);

  if (!feature) {
    return "unknown";
  }

  const version = resolveVersion(feature);

  if (!version) {
    return "unknown";
  }

  return gateStatusFor(version, gate);
}

function approveGate(featureName, gate) {
  // Read ONCE and mutate that same object. The old implementation called
  // getFeature() — which re-reads the file — so the mutation was applied to a
  // throwaway object and discarded when `state` was saved.
  const state = getWorkflowState();
  const feature = findFeature(state, featureName);

  if (!feature) {
    console.error(`❌ Feature "${featureName}" not found.`);
    return false;
  }

  const version = resolveVersion(feature);

  if (!version) {
    console.error(`❌ Feature "${featureName}" has no versions.`);
    return false;
  }

  version.gates = version.gates || {};
  version.gates[gate] = GATE_APPROVED;

  version.history = version.history || [];
  version.history.push({
    event: `${gate}_approved`,
    timestamp: new Date().toISOString()
  });

  saveWorkflowState(state);
  console.log(`✅ Gate "${gate}" approved for feature "${featureName}".`);
  return true;
}

function isGateApproved(featureName, gate) {
  return gateStatus(featureName, gate) === GATE_APPROVED;
}

// ---------- GATE REQUIREMENT VERIFICATION ----------
//
// Approving a gate is an assertion that the work it certifies is actually done.
// Without these checks `sdrive approve` would happily mark an empty or unfinished
// feature as approved and write a history/audit entry saying so — a governance
// record that contradicts the repository. Verification happens BEFORE any write,
// so a failed check leaves the state file untouched.

// Each gate certifies everything before it, so order matters.
const GATE_ORDER = ["specification", "planning", "implementation", "review"];

// Specs are lifecycle-partitioned; governance is deliberately not.
const SPEC_STAGES = ["backlog", "ongoing", "completed"];

// Locate where a feature version actually lives under specs/.
function findSpecLocation(root, featureName, versionId) {
  for (const stage of SPEC_STAGES) {
    const dir = path.join(root, ".sdrive", "specs", stage, featureName, versionId);

    if (fs.existsSync(dir)) {
      return { stage, dir };
    }
  }

  return null;
}

function readJsonIfPresent(file) {
  try {
    return JSON.parse(fs.readFileSync(file, "utf8"));
  } catch (error) {
    return null;
  }
}

// `sdrive test` writes test-evidence.json next to the governance artifacts.
// Projects initialised before evidence enforcement existed do not have the
// config key; they keep the old behaviour until they opt in (init writes true
// for new projects, `sdrive config:set governance.requireTestEvidence true`
// opts an existing one in).
function testEvidencePolicy(root) {
  const config = readJsonIfPresent(path.join(root, ".sdrive", "config.json")) || {};
  const governance = config.governance || {};

  return {
    required: governance.requireTestEvidence === true,
    allowStale: governance.allowStaleEvidence === true,
    structuredReview: governance.requireStructuredReview === true,
    // Security and performance audits inside review are opt-in: turning them on for
    // existing projects would refuse every in-flight feature at once. Off by default
    // means 0.1.53 projects behave exactly as before; the audit itself still runs when
    // the review agent is asked for it.
    security: governance.requireReviewSecurity === true,
    performance: governance.requireReviewPerformance === true,
    // "I could not check" is an admission, not a pass - so `not_verified` blocks unless
    // the project says otherwise. The escape hatch exists for environments that
    // genuinely cannot run a scanner or start the app.
    allowUnverifiedSecurity: governance.allowUnverifiedSecurity === true,
    allowUnverifiedPerformance: governance.allowUnverifiedPerformance === true,
    // Red-before-green: a test that passes without the change proves nothing. Opt-in,
    // and grandfathered per feature, because demanding proof from work that was
    // proposed under the old rules would refuse every in-flight feature at once.
    redGreen: governance.requireRedGreen === true,
    redGreenEnforceFrom:
      typeof governance.redGreenEnforceFrom === "string" ? governance.redGreenEnforceFrom : null
  };
}

// ---------- GRANDFATHERING ----------
//
// "It only affects features proposed after the upgrade" has to be a mechanism, not a
// promise. The signal is the feature's earliest recorded activity: every gate approval
// pushes a timestamped history entry, so work that was in flight before the cutoff has
// a stamp from before it and work proposed afterwards has one after it.
//
// No timestamp at all means the age is unknown, and unknown is grandfathered. Refusing
// work of unknowable age is exactly the deadlock this mechanism exists to prevent, and
// a feature with no history at all has not agreed to anything yet anyway.
function earliestActivityAt(version) {
  const stamps = [];

  for (const entry of (version && version.history) || []) {
    if (entry && typeof entry.timestamp === "string") stamps.push(entry.timestamp);
  }

  for (const value of Object.values((version && version.gates) || {})) {
    if (value && typeof value === "object" && typeof value.at === "string") stamps.push(value.at);
  }

  if (stamps.length === 0) return null;

  const parsed = stamps.map((stamp) => Date.parse(stamp)).filter((time) => !Number.isNaN(time));

  return parsed.length === 0 ? null : new Date(Math.min(...parsed)).toISOString();
}

function isGrandfatheredVersion(version, cutoff) {
  // No cutoff recorded means the check was never switched on with a date attached, so
  // there is nothing to enforce against.
  if (!cutoff) return true;

  const earliest = earliestActivityAt(version);

  if (!earliest) return true;

  return Date.parse(earliest) < Date.parse(cutoff);
}

// ---------- RED-BEFORE-GREEN BLOCKERS ----------
//
// Coverage asks "is this criterion tested?". This asks "would that test have failed
// without the work?" - the only question that separates a real test from a decorative
// one. `sdrive test --prove` answers it by running the suite at the base commit.
function redGreenBlockers({ evidence, specJson, traceJson, featureName }) {
  const blockers = [];

  if (!evidence) {
    blockers.push(
      `Red-before-green is required but there is no test-evidence.json - run \`sdrive test ${featureName} --prove\`.`
    );

    return blockers;
  }

  const effective = collectEffectiveAcceptanceCriteria(specJson);
  const tested = collectTestedAcceptanceCriteria(traceJson);
  const inScope = effective.filter((ac) => tested.includes(ac));

  if (inScope.length === 0) {
    // Nothing covered means the coverage check is already refusing; adding a second
    // complaint about the same absence would bury the actionable one.
    return blockers;
  }

  const recorded = new Map(
    (Array.isArray(evidence.redGreen) ? evidence.redGreen : [])
      .filter((entry) => entry && typeof entry.ac === "string")
      .map((entry) => [entry.ac, entry])
  );

  const missing = inScope.filter((ac) => !recorded.has(ac));

  if (missing.length > 0) {
    blockers.push(
      `${missing.length} of ${inScope.length} covered acceptance criteria have no red-before-green evidence ` +
        `(${missing.slice(0, 6).join(", ")}${missing.length > 6 ? ", ..." : ""}) - ` +
        `run \`sdrive test ${featureName} --prove\` so the suite is also run at the base commit.`
    );
  }

  // Recorded, but the suite passed there too. That is the vacuous-test case: the work
  // is not what makes these tests pass, so they cannot certify it.
  const unproven = inScope
    .filter((ac) => recorded.has(ac) && recorded.get(ac).proven !== true)
    .map((ac) => {
      const entry = recorded.get(ac);
      const base = entry.baseExitCode === undefined ? "" : ` (exit ${entry.baseExitCode} at base)`;

      return `${ac}${base}`;
    });

  if (unproven.length > 0) {
    blockers.push(
      `${unproven.length} acceptance criteria are covered by tests that also pass without the work ` +
        `(${unproven.slice(0, 6).join(", ")}${unproven.length > 6 ? ", ..." : ""}) - ` +
        "a test that passes before and after the change does not certify it. Strengthen the assertions, or withdraw the criterion with a reason."
    );
  }

  return blockers;
}

// ---------- SECURITY / PERFORMANCE AUDIT RECORD ----------
//
// `/sdrive:secure` and `/sdrive:performance` can fix things, but only if someone runs
// them and nothing made review care. These checks move the ANALYSIS half of those
// commands into the gate - the REMEDIATION half stays where it is, because a review
// that edits code moves HEAD and invalidates the very verdict it is writing.
//
// Four states, and the difference between the last two is the whole safety property:
//   pass            measured and clean
//   fail            a finding that requires a fix - blocks
//   not_applicable  nothing here to measure; needs a reason ("this is not a claim
//                   anyone can skip: 'nothing to measure' must be stated")
//   not_verified    it could not be measured; needs a reason AND an opt-out, because an
//                   unverified security check on a release is exactly what a
//                   prompt-only rule used to let through
const AUDIT_STATES = ["pass", "fail", "not_applicable", "not_verified"];

function auditBlockers(reviewJson, section, label, options) {
  const blockers = [];
  const record = reviewJson[section];

  if (!record) {
    blockers.push(
      `review.json has no \`${section}\` audit, so ${label} is not recorded. Run \`/sdrive:review\` and record the result: pass, fail, not_applicable with a reason, or not_verified with a reason.`
    );
    return blockers;
  }

  const status = record.status;
  const reason = typeof record.reason === "string" ? record.reason.trim() : "";

  if (!AUDIT_STATES.includes(status)) {
    blockers.push(
      `review.json \`${section}.status\` is "${status || "missing"}", which is not one of ${AUDIT_STATES.join(
        ", "
      )}.`
    );
    return blockers;
  }

  if (status === "fail") {
    blockers.push(
      `review.json records a failing ${label}. Clear the findings with \`${options.fixWith}\`, then re-run \`sdrive test\` and \`/sdrive:review\`.`
    );
  }

  if (status === "not_verified") {
    if (!reason) {
      blockers.push(
        `review.json records ${label} as "not_verified" with no reason. State what could not be checked and why.`
      );
    }

    if (!options.allowUnverified) {
      blockers.push(
        `review.json records ${label} as "not_verified", and this project does not accept unverified audits. Install the missing tool or runtime and re-run \`/sdrive:review\`, or accept it explicitly with \`sdrive config:set governance.${options.allowKey} true\`.`
      );
    }
  }

  if (status === "not_applicable" && !reason) {
    blockers.push(
      `review.json records ${label} as "not_applicable" with no reason. "Nothing to measure" is a claim - state it.`
    );
  }

  return blockers;
}

// A PASS verdict sitting next to an open high-severity finding is a contradiction, and
// the cheapest evidence that a review was rubber-stamped. Both halves are already
// required fields, so this detector needs no new input from the reviewer.
function contradictionBlockers(reviewJson) {
  const findings = Array.isArray(reviewJson.findings) ? reviewJson.findings : [];
  const blocking = findings.filter(
    (finding) => finding && finding.severity === "high" && finding.fixRequired === true
  );

  if (reviewJson.status === "PASS" && blocking.length > 0) {
    return [
      `review.json records status "PASS" while ${blocking.length} high-severity finding(s) require a fix ("${
        blocking[0].issue
      }"). A fix-required finding is a FAIL verdict.`
    ];
  }

  return [];
}

// True when `ancestor` is `head` or can be reached from it. The review gate
// records the commit a verdict was written against, and writing that record is
// itself a commit - so demanding equality with HEAD is unsatisfiable by
// construction. What matters is that the reviewed commit is still contained in
// the history being approved: everything after it is bookkeeping, not code.
function isAncestorOrSelf(root, ancestor, head) {
  if (!ancestor || !head) return false;
  if (ancestor === head) return true;

  try {
    execFileSync("git", ["merge-base", "--is-ancestor", ancestor, head], {
      cwd: root,
      stdio: "ignore"
    });
    return true;
  } catch (error) {
    return false;
  }
}

function headCommit(root) {
  try {
    return execFileSync("git", ["rev-parse", "HEAD"], {
      cwd: root,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"]
    }).trim();
  } catch (error) {
    return "";
  }
}

// Task counts for the implementation gate.
//
// A task is one of three things, not two:
//   done       `completed: true`
//   resolved   descoped with a stated reason (`resolution.reason`)
//   outstanding  everything else
//
// Resolved is deliberately its own bucket. Counting a resolved task as incomplete
// makes a descoped feature unarchivable - the deadlock that has no legitimate exit
// except implementing the impossible or deleting the record. Counting it as done
// would put a false completion in the governance record, which is the one thing
// this gate exists to prevent. So it is neither: it is reported.
function countTasks(tasksJson) {
  let total = 0;
  let done = 0;
  let resolved = 0;
  const resolvedTasks = [];

  for (const phase of (tasksJson && tasksJson.phases) || []) {
    for (const task of phase.tasks || []) {
      total += 1;

      if (task.completed === true) {
        done += 1;
      } else if (isResolved(task)) {
        resolved += 1;
        resolvedTasks.push({ id: task.id, ...resolutionOf(task) });
      }
    }
  }

  return { total, done, resolved, outstanding: total - done - resolved, resolvedTasks };
}

// Acceptance criteria are declared on the user stories in spec.json. Coverage is
// always measured against THESE, never against the traceability matrix's own rows —
// otherwise a criterion that is missing from the matrix would silently stop counting
// and the feature would look fully covered.
function eachAcceptanceCriterion(specJson, visit) {
  for (const story of (specJson && specJson.userStories) || []) {
    for (const ac of story.acceptanceCriteria || []) {
      if (ac && ac.id) visit(ac);
    }
  }
}

// Every declared criterion, withdrawn ones included. "What did the spec ask for" and
// "what is still in scope" are different questions, and answering both with one list
// is how a criterion changes state without anyone recording that it did.
function collectAcceptanceCriteria(specJson) {
  const ids = [];

  eachAcceptanceCriterion(specJson, (ac) => {
    if (!ids.includes(ac.id)) {
      ids.push(ac.id);
    }
  });

  return ids;
}

// A withdrawal only counts when it says why. `spec.schema.json` enforces the same two
// fields with minimum lengths; this checks presence, because the gate reads `spec.json`
// directly and cannot assume `sdrive validate` was run first. A bare `{"withdrawn": true}`
// is therefore NOT a withdrawal: the criterion stays in coverage and is reported.
function withdrawalIsSubstantiated(ac) {
  return Boolean(
    String(ac.withdrawnReason || "").trim() && String(ac.withdrawnEvidence || "").trim()
  );
}

// Criteria the specification itself places out of scope (`withdrawn: true`).
//
// An acceptance criterion can describe behaviour that does not exist anywhere - a
// provider endpoint that was never published, a report nobody can query. It cannot be
// implemented, and deleting it would quietly rewrite a specification that has already
// been reviewed. Withdrawal keeps the ID, the reason, and a citation in the record,
// and removes the criterion from coverage instead.
//
// It is deliberately NOT a way to clear an untested criterion:
//   - `spec.schema.json` requires `withdrawnReason` and `withdrawnEvidence` whenever
//     `withdrawn` is true, so an unnamed withdrawal is not a valid spec;
//   - an unsubstantiated withdrawal is refused by the review gate, not honoured;
//   - every consumer that computes coverage reports the withdrawn list;
//   - the review gate refuses when withdrawing has left nothing in scope.
function collectWithdrawnAcceptanceCriteria(specJson) {
  const withdrawn = [];

  eachAcceptanceCriterion(specJson, (ac) => {
    if (ac.withdrawn !== true) return;
    if (withdrawn.some((entry) => entry.id === ac.id)) return;

    withdrawn.push({
      id: ac.id,
      reason: String(ac.withdrawnReason || ""),
      evidence: String(ac.withdrawnEvidence || ""),
      substantiated: withdrawalIsSubstantiated(ac)
    });
  });

  return withdrawn;
}

// The withdrawals that actually take a criterion out of scope.
function collectSubstantiatedWithdrawals(specJson) {
  return collectWithdrawnAcceptanceCriteria(specJson).filter((entry) => entry.substantiated);
}

// The set coverage is actually measured against.
function collectEffectiveAcceptanceCriteria(specJson) {
  const excluded = collectSubstantiatedWithdrawals(specJson).map((entry) => entry.id);

  return collectAcceptanceCriteria(specJson).filter((id) => !excluded.includes(id));
}

// Shared wording, so the planning gate, the review gate, and archive cannot describe
// the same list three different ways.
function describeWithdrawnCriteria(withdrawn) {
  const shown = withdrawn.slice(0, 6).map((entry) => entry.id).join(", ");
  const suffix = withdrawn.length > 6 ? ", ..." : "";

  return `${withdrawn.length} acceptance criteria are withdrawn and excluded from coverage (${shown}${suffix}). Reasons and evidence are recorded in spec.json.`;
}

// A criterion counts as tested only when a traceability row links it to at least one
// test AND that row is complete. A row with no test ID, or one still in progress, is
// not evidence that anything was verified.
function collectTestedAcceptanceCriteria(traceJson) {
  const ids = [];

  for (const row of (traceJson && traceJson.rows) || []) {
    const linkedTests = Array.isArray(row.testIds) ? row.testIds.length : 0;

    if (linkedTests === 0 || row.status !== "complete") {
      continue;
    }

    for (const ac of row.acceptanceCriteriaIds || []) {
      if (!ids.includes(ac)) {
        ids.push(ac);
      }
    }
  }

  return ids;
}

// Which criteria are planned for. spec.json links requirements -> ACs, and tasks link
// back to requirements (`linkedRequirements` is required on every task), so that chain
// is the reliable route. Tasks' own `linkedAcceptanceCriteria` is optional in the
// schema, so relying on it alone would falsely warn about correctly planned features.
function collectPlannedAcceptanceCriteria(specJson, tasksJson) {
  const acsByRequirement = new Map();

  for (const group of ["functionalRequirements", "nonFunctionalRequirements"]) {
    for (const requirement of (specJson && specJson[group]) || []) {
      if (requirement && requirement.id) {
        acsByRequirement.set(requirement.id, requirement.linkedAcceptanceCriteria || []);
      }
    }
  }

  const planned = new Set();

  for (const phase of (tasksJson && tasksJson.phases) || []) {
    for (const task of phase.tasks || []) {
      for (const ac of task.linkedAcceptanceCriteria || []) {
        planned.add(ac);
      }

      for (const requirementId of task.linkedRequirements || []) {
        for (const ac of acsByRequirement.get(requirementId) || []) {
          planned.add(ac);
        }
      }
    }
  }

  return planned;
}

// Returns { ok, blockers, warnings, location, current, tasks }.
// `ok === false` means the gate must NOT be approved and nothing may be written.
function checkGateRequirements(root, feature, version, gate) {
  const blockers = [];
  const warnings = [];
  const gates = version.gates || {};
  const location = findSpecLocation(root, feature.name, version.id);
  const gov = path.join(root, ".sdrive", "governance", feature.name, version.id);
  const govFile = (name) => path.join(gov, name);

  if (!location) {
    blockers.push(
      `No spec folder for "${feature.name}" ${version.id} under .sdrive/specs/{${SPEC_STAGES.join(", ")}}/`
    );
  }

  if (location && location.stage === "completed") {
    blockers.push(
      `"${feature.name}" is archived in specs/completed/. Archived features are immutable. Use \`sdrive version:new ${feature.name}\` only for new scope; the completed version stays archived.`
    );
  }

  if (version.phase === "completed") {
    blockers.push(`Version "${version.id}" is already completed.`);
  }

  // Prerequisite gates must already be approved.
  //
  // The list is the slice of GATE_ORDER strictly BEFORE `gate`, then filtered against
  // `gate` itself. The slice already excludes it; the filter is there because the one
  // refusal that is always wrong is naming the gate being approved as its own unmet
  // prerequisite. A user cannot satisfy that, since approving the prerequisite IS the
  // action being refused, so it must be impossible for any ordering of GATE_ORDER to
  // produce it.
  const gateIndex = Math.max(GATE_ORDER.indexOf(gate), 0);
  const prerequisites = GATE_ORDER.slice(0, gateIndex).filter((earlier) => earlier !== gate);

  prerequisites.forEach((earlier) => {
    if (!isGateApprovedFor(version, earlier)) {
      blockers.push(
        `Prerequisite gate "${earlier}" is "${gateStatusFor(version, earlier)}", not "approved" ` +
          `(required before "${gate}"; order: ${GATE_ORDER.join(" -> ")}).`
      );
    }
  });

  const requireSpecFile = (name, why) => {
    if (location && !fs.existsSync(path.join(location.dir, name))) {
      blockers.push(`Missing ${name} in the version folder (${why}).`);
    }
  };

  const requireGovFile = (name, why) => {
    if (!fs.existsSync(govFile(name))) {
      blockers.push(`Missing ${name} in .sdrive/governance/${feature.name}/${version.id}/ (${why}).`);
    }
  };

  let tasks = null;

  if (gate === "specification") {
    requireSpecFile("spec.md", "the specification being approved");
    requireGovFile("spec.json", "machine-readable specification");
  }

  if (gate === "planning") {
    requireSpecFile("plan.md", "the technical plan");
    requireSpecFile("tasks.md", "the task list");
    requireGovFile("plan.json", "machine-readable plan");
    requireGovFile("tasks.json", "machine-readable tasks");
    requireGovFile("traceability.json", "requirement-to-task traceability");

    // Every acceptance criterion has to be planned for, otherwise the review gate's
    // coverage requirement can never be met and the feature dead-ends at review.
    // Advisory rather than blocking: `linkedAcceptanceCriteria` is optional in the
    // tasks schema, so a plan that links only requirements is warned about, not rejected.
    const specJson = readJsonIfPresent(govFile("spec.json"));
    const tasksJson = readJsonIfPresent(govFile("tasks.json"));

    if (specJson && tasksJson) {
      const planned = collectPlannedAcceptanceCriteria(specJson, tasksJson);
      const withdrawn = collectWithdrawnAcceptanceCriteria(specJson);
      const substantiated = withdrawn.filter((entry) => entry.substantiated);
      const unplanned = collectEffectiveAcceptanceCriteria(specJson).filter((ac) => !planned.has(ac));

      if (unplanned.length > 0) {
        warnings.push(
          `${unplanned.length} acceptance criteria are not linked to any task (${unplanned
            .slice(0, 6)
            .join(", ")}${unplanned.length > 6 ? ", ..." : ""}). The review gate needs a passing test for every one of them - plan them explicitly.`
        );
      }

      // Withdrawal is a decision someone made, so it is always reported - never a
      // criterion that quietly stopped appearing in the count.
      if (substantiated.length > 0) {
        warnings.push(describeWithdrawnCriteria(substantiated));
      }

      if (withdrawn.length > substantiated.length) {
        warnings.push(
          `${withdrawn.length - substantiated.length} acceptance criteria are marked withdrawn without a reason and evidence (${withdrawn
            .filter((entry) => !entry.substantiated)
            .slice(0, 6)
            .map((entry) => entry.id)
            .join(", ")}). Fill in \`withdrawnReason\` and \`withdrawnEvidence\` in spec.json - the review gate refuses an unexplained withdrawal.`
        );
      }
    }
  }

  if (gate === "implementation") {
    const tasksPath = govFile("tasks.json");

    if (!fs.existsSync(tasksPath)) {
      blockers.push("Missing tasks.json, so finished work cannot be confirmed.");
    } else {
      tasks = countTasks(readJsonIfPresent(tasksPath));

      if (tasks.total === 0) {
        blockers.push("tasks.json contains no tasks, so there is no work to certify.");
      } else if (tasks.outstanding > 0) {
        blockers.push(
          `${tasks.outstanding} of ${tasks.total} tasks are still incomplete in tasks.json` +
            (tasks.resolved > 0 ? ` (${tasks.done} completed, ${tasks.resolved} descoped).` : ".")
        );
      }

      // A descope is a decision someone made, so it is always named. Silent scope
      // reduction is how a "finished" feature quietly comes to mean something
      // narrower than the specification that was approved.
      if (tasks.resolved > 0) {
        warnings.push(describeResolved(tasks.resolvedTasks, "tasks"));
      }
    }

    const verificationPath = govFile("verification.json");

    if (fs.existsSync(verificationPath)) {
      const status = (readJsonIfPresent(verificationPath) || {}).status;

      if (status === "fail") {
        blockers.push(
          `verification.json reports status "fail" - run \`sdrive verify ${feature.name}\` after fixing it.`
        );
      } else if (status && status !== "pass" && status !== "warn") {
        warnings.push(`verification.json has an unrecognised status "${status}".`);
      }
    } else {
      warnings.push(`No verification.json yet - run \`sdrive verify ${feature.name}\` for a spec-to-code check.`);
    }
  }

  if (gate === "review") {
    const reviewPolicy = testEvidencePolicy(root);
    const reviewPath = location ? path.join(location.dir, "review.md") : null;

    if (!reviewPath || !fs.existsSync(reviewPath)) {
      blockers.push("Missing review.md in the version folder, so there is no verdict to approve.");
    } else if (!/Status:\s*PASS/i.test(fs.readFileSync(reviewPath, "utf8"))) {
      blockers.push(
        `review.md does not record \`Status: PASS\` - a failing or torn verdict cannot be approved.`
      );
    }

    // Structured review record. New projects require it; existing projects may
    // still approve a prose-only verdict until they opt in with
    // `sdrive config:set governance.requireStructuredReview true`.
    const reviewJson = readJsonIfPresent(govFile("review.json"));

    if (!reviewJson && reviewPolicy.structuredReview) {
      blockers.push(
        `Missing review.json for ${feature.name} ${version.id} - run /sdrive:review ${feature.name} to record the structured verdict.`
      );
    }

    if (reviewJson) {
      if (reviewJson.status !== "PASS") {
        blockers.push(
          `review.json records status "${reviewJson.status || "missing"}", not "PASS".`
        );
      }

      if (reviewJson.feature !== feature.name || reviewJson.version !== version.id) {
        blockers.push(
          `review.json belongs to "${reviewJson.feature || "unknown"}" ${reviewJson.version || "unknown"}, not "${feature.name}" ${version.id}.`
        );
      }

      if (!reviewJson.reviewedBy) {
        blockers.push("review.json does not record who performed the review.");
      }

      const head = headCommit(root);

      // A reviewed commit only goes stale when it is no longer in HEAD's
      // history. Demanding the two be equal made every review unapprovable:
      // recording the commit that was reviewed moves HEAD past it.
      if (head && !isAncestorOrSelf(root, reviewJson.commit, head)) {
        blockers.push(
          `review.json is for commit ${String(reviewJson.commit || "unknown").slice(0, 8)}, which is not in HEAD's (${head.slice(0, 8)}) history - re-run the review.`
        );
      }

      if (feature.assignee && reviewJson.reviewedBy === feature.assignee) {
        warnings.push(
          `"${reviewJson.reviewedBy}" is both the assignee and the reviewer. Prefer an independent reviewer for the record.`
        );
      }
    }

    // Security and performance are part of the review now, when the project opts in.
    // The record is what makes the handoff survivable: a session that ends mid-review
    // leaves review.json naming the command that clears each finding, so `sdrive status`
    // in another editor says what to do next instead of "run the tests again".
    if (reviewJson && (reviewPolicy.security || reviewPolicy.performance)) {
      if (reviewPolicy.security) {
        blockers.push(
          ...auditBlockers(reviewJson, "security", "the security audit", {
            fixWith: `/sdrive:secure ${feature.name}`,
            allowUnverified: reviewPolicy.allowUnverifiedSecurity,
            allowKey: "allowUnverifiedSecurity"
          })
        );
      }

      if (reviewPolicy.performance) {
        blockers.push(
          ...auditBlockers(reviewJson, "performance", "the performance audit", {
            fixWith: `/sdrive:performance ${feature.name}`,
            allowUnverified: reviewPolicy.allowUnverifiedPerformance,
            allowKey: "allowUnverifiedPerformance"
          })
        );
      }

      blockers.push(...contradictionBlockers(reviewJson));
    }

    // Coverage is the whole point of this gate. Approving review is what unlocks
    // /sdrive:archive, and archive is what merges to the target branch and moves the
    // feature to completed/. An untested feature that reaches completed/ is already on
    // the target branch, so its tests can no longer gate anything - the window to
    // verify it has closed. That makes coverage a BLOCKER here, enforced in code.
    // It used to be asked for only in the review agent's prompt, and a prompt is not
    // a gate: a review could write `Status: PASS` at 0% coverage and be approved.
    const traceJson = readJsonIfPresent(govFile("traceability.json"));

    if (!traceJson) {
      blockers.push(
        "Missing or unreadable traceability.json, so test coverage cannot be verified."
      );
    } else {
      const specJson = readJsonIfPresent(govFile("spec.json"));
      const declaredAcs = collectAcceptanceCriteria(specJson);
      const withdrawnAcs = collectWithdrawnAcceptanceCriteria(specJson);
      const substantiatedAcs = collectSubstantiatedWithdrawals(specJson);
      const unsubstantiatedAcs = withdrawnAcs.filter((entry) => !entry.substantiated);
      const effectiveAcs = collectEffectiveAcceptanceCriteria(specJson);
      const testedAcs = collectTestedAcceptanceCriteria(traceJson);
      // Coverage is measured against the criteria that are still in scope. A withdrawn
      // criterion is not an untested one, and counting it as untested would make an
      // accurate specification impossible to archive.
      const untested = effectiveAcs.filter((ac) => !testedAcs.includes(ac));

      if (declaredAcs.length === 0) {
        warnings.push(
          "spec.json declares no acceptance criteria, so coverage could not be computed."
        );
      } else if (effectiveAcs.length === 0) {
        // Every criterion withdrawn is not a fully covered feature, it is a feature with
        // nothing left to verify. Without this refusal, `withdrawn: true` on all of them
        // would be a one-line bypass of the coverage gate.
        blockers.push(
          `All ${declaredAcs.length} acceptance criteria are withdrawn, so nothing is left in scope to verify. ` +
            "Keep at least one criterion in coverage, or describe the excluded surface in `overview.outOfScope` instead of withdrawing every criterion."
        );
      } else if (untested.length > 0) {
        blockers.push(
          `${untested.length} of ${effectiveAcs.length} acceptance criteria have no passing test (${untested
            .slice(0, 6)
            .join(", ")}${untested.length > 6 ? ", ..." : ""}) - run \`/sdrive:test ${feature.name}\` first, then re-run the review.`
        );
      }

      // A withdrawal nobody explained is not a withdrawal. This is checked here rather
      // than trusted to `sdrive validate`, because approve reads spec.json directly and
      // a hand-edited flag must not be worth more than a passing test.
      if (unsubstantiatedAcs.length > 0) {
        blockers.push(
          `${unsubstantiatedAcs.length} acceptance criteria are marked withdrawn without a reason and evidence (${unsubstantiatedAcs
            .slice(0, 6)
            .map((entry) => entry.id)
            .join(", ")}${unsubstantiatedAcs.length > 6 ? ", ..." : ""}). Set \`withdrawnReason\` and \`withdrawnEvidence\` in spec.json, or remove the flag - until then the criterion still counts as untested.`
        );
      }

      // Reported after the verdict either way: withdrawing scope is a decision the
      // archive record must mention, not a silent reduction of the denominator.
      if (substantiatedAcs.length > 0 && effectiveAcs.length > 0) {
        warnings.push(describeWithdrawnCriteria(substantiatedAcs));
      }
    }

    // Evidence is a fact, not a claim: `sdrive test` records the command, exit
    // code, counts, commit, and output hash. When the project opts in, a review
    // cannot be approved on hand-written JSON alone.
    const policy = reviewPolicy;

    if (policy.required) {
      const evidence = readJsonIfPresent(govFile("test-evidence.json"));

      if (!evidence) {
        blockers.push(
          `No test-evidence.json for ${feature.name} ${version.id} - run \`sdrive test ${feature.name}\` before approving review.`
        );
      } else {
        if (evidence.exitCode !== 0) {
          blockers.push(
            `test-evidence.json records a failing test run (exit ${evidence.exitCode}${evidence.timedOut ? ", timed out" : ""}).`
          );
        }

        if (evidence.summary && Number(evidence.summary.failed) > 0) {
          blockers.push(
            `test-evidence.json records ${evidence.summary.failed} failing test(s).`
          );
        }

        const noResults =
          (!evidence.summary || Number(evidence.summary.total) === 0) &&
          (!Array.isArray(evidence.testIds) || evidence.testIds.length === 0);

        if (noResults) {
          blockers.push(
            "test-evidence.json contains no recognisable test results - configure a reporter (JUnit/Jest/pytest/node:test output) or print TEST-### IDs."
          );
        }

        if (!policy.allowStale) {
          const head = headCommit(root);

          if (head && evidence.commit !== head) {
            blockers.push(
              `test-evidence.json is from commit ${String(evidence.commit || "unknown").slice(0, 8)}, HEAD is ${head.slice(0, 8)} - re-run \`sdrive test ${feature.name}\`.`
            );
          }
        }
      }
    }

    // Red-before-green. Off by default; grandfathered per feature so that switching it
    // on never refuses work that was already in flight when the project opted in.
    if (policy.redGreen) {
      if (isGrandfatheredVersion(version, policy.redGreenEnforceFrom)) {
        warnings.push(
          `Red-before-green is switched on, but ${feature.name} ${version.id} predates the cutoff ` +
            `(${policy.redGreenEnforceFrom || "no cutoff recorded"}), so it is grandfathered. ` +
            "Features proposed after the cutoff must prove their tests fail without the work."
        );
      } else {
        blockers.push(
          ...redGreenBlockers({
            evidence: readJsonIfPresent(govFile("test-evidence.json")),
            specJson: readJsonIfPresent(govFile("spec.json")),
            traceJson: readJsonIfPresent(govFile("traceability.json")),
            featureName: feature.name
          })
        );
      }
    }

    // The coverage report is a human-readable artifact. Its absence weakens the audit
    // trail, but traceability.json above is the machine-checkable source of truth, so
    // a missing report warns rather than blocks.
    const reportsDir = path.join(root, ".sdrive", "reports", "tests");
    const reportPrefix = `test-report-${feature.name}-${version.id}-`;

    if (!fs.existsSync(reportsDir)) {
      warnings.push("No .sdrive/reports/tests/ directory, so no test report was found.");
    } else if (!fs.readdirSync(reportsDir).some((f) => f.startsWith(reportPrefix))) {
      warnings.push(
        `No test report matching ${reportPrefix}<date>.md in .sdrive/reports/tests/.`
      );
    }
  }

  // Overwriting a decision is a deliberate act and is called out, never silent.
  const current = gates[gate];

  if (current === "rejected") {
    warnings.push(
      `Gate "${gate}" is currently "rejected". Approving overwrites that rejection.`
    );
  } else if (current === "in_progress") {
    warnings.push(`Gate "${gate}" is currently "in_progress".`);
  } else if (isGateApprovedFor(version, gate)) {
    warnings.push(`Gate "${gate}" is already approved.`);
  }

  // `approved` is returned so callers never have to re-test the stored string. `current`
  // keeps its original "undefined when unset" shape for existing readers.
  return {
    ok: blockers.length === 0,
    blockers,
    warnings,
    location,
    current,
    approved: isGateApprovedFor(version, gate),
    tasks
  };
}

module.exports = {
  getWorkflowState,
  saveWorkflowState,
  resolveVersion,
  findFeature,
  getFeature,
  GATE_APPROVED,
  gateStatusFor,
  isGateApprovedFor,
  allGatesApproved,
  gateStatus,
  approveGate,
  isGateApproved,
  GATE_ORDER,
  DELEGATABLE_GATES,
  approvalPolicy,
  canDelegateGate,
  SPEC_STAGES,
  findSpecLocation,
  collectAcceptanceCriteria,
  collectWithdrawnAcceptanceCriteria,
  collectSubstantiatedWithdrawals,
  collectEffectiveAcceptanceCriteria,
  collectTestedAcceptanceCriteria,
  redGreenBlockers,
  isGrandfatheredVersion,
  earliestActivityAt,
  AUDIT_STATES,
  auditBlockers,
  contradictionBlockers,
  testEvidencePolicy,
  checkGateRequirements
};