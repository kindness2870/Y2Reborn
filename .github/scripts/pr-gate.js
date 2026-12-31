// The pull request gate: a change is talked about in an issue first, and the maintainer says yes by adding
// the `approved` label to that issue (CONTRIBUTING.md). A pull request that links no approved issue, or that is
// larger than the limit, gets one comment saying what to do and is closed; when it passes later (the issue was
// approved, the description now links it, the maintainer added `approved` to the pull request itself) it is
// opened again. No dependencies: the workflow passes GitHub's client in; the decisions below are plain and tested
// by Y2Linux's tests/test_pr_gate.py. Y2Linux and Y2Reborn carry the same file.
//
// Runs as pull_request_target, with the base branch's copy of this file. It never checks out, builds or runs the
// pull request's code: it reads only the pull request's description, labels and list of changed files.

const OWNER = 'SchulzCode';
const REPOS = ['Y2Linux', 'Y2Reborn'];
const APPROVED = 'approved';
const NEEDS_APPROVAL = 'needs-approval';
const MARK = '<!-- pr-gate -->';
// Changed lines (added plus removed) a pull request may have; see CONTRIBUTING.md.
const MAX_LINES = 400;
// A change this small (typo, one-line fix) needs no issue first.
const SMALL_LINES = 20;
// Pull requests opened before the gate are left to the maintainer.
const GATE_SINCE = '2026-12-02T00:00:00Z';
// Files whose lines are not counted: recorded outputs, vendored sources, lock files, Markdown, and Reborn's skin
// folders, previews and SVG art (a skin is welcome as a folder; its engine changes still count).
const NOT_COUNTED = [
  /^tests\/platform_goldens\//, /^tests\/fixtures\//, /(^|\/)vendor\//, /(^|\/)[^/]*\.lock$/, /\.md$/i,
  /^(community-)?skins\//, /^docs\/ui\/previews\//, /\.svg$/i,
];

/** The issues a pull request's title and description point at, as "Repo#N" keys. */
function linkedIssues(text, thisRepo) {
  const found = new Set();
  const body = text || '';
  const add = (repo, number) => {
    const match = REPOS.find((name) => name.toLowerCase() === String(repo).toLowerCase());
    if (match) found.add(`${match}#${Number(number)}`);
  };
  // Full links: https://github.com/SchulzCode/Y2Reborn/issues/239
  for (const m of body.matchAll(/github\.com\/SchulzCode\/(Y2Linux|Y2Reborn)\/issues\/(\d+)/gi)) add(m[1], m[2]);
  // Short forms: SchulzCode/Y2Reborn#239, Y2Reborn#239, Y2Reborn #239
  for (const m of body.matchAll(/(?:SchulzCode\/)?\b(Y2Linux|Y2Reborn)\s?#(\d+)/gi)) add(m[1], m[2]);
  // A bare #239 is this repository's (but not when it follows a repository name, handled above).
  for (const m of body.matchAll(/(^|[^\w/#])#(\d+)\b/g)) {
    const before = body.slice(Math.max(0, m.index - 9), m.index + m[1].length);
    if (!/(Y2Linux|Y2Reborn)\s?$/i.test(before)) add(thisRepo, m[2]);
  }
  return [...found];
}

/** The changed lines that count towards the limit. */
function countedLines(files) {
  return files
    .filter((file) => !NOT_COUNTED.some((pattern) => pattern.test(file.filename)))
    .reduce((sum, file) => sum + (file.additions || 0) + (file.deletions || 0), 0);
}

/** Whether the pull request may stay open, and what is missing. All inputs are plain facts. */
function decide({ maintainer, trusted, prApproved, approvedIssues, lines }) {
  if (maintainer || prApproved) return { pass: true, missing: [] };
  const missing = [];
  if (!trusted && lines > SMALL_LINES && approvedIssues.length === 0) missing.push('issue');
  if (lines > MAX_LINES) missing.push('size');
  return { pass: missing.length === 0, missing };
}

/** The comment for a pull request that does not pass. */
function comment(missing, lines, login) {
  const parts = [
    MARK,
    `Thanks for your work on this, @${login}! This pull request was closed automatically, because changes to Y2Linux `
      + 'and Y2Reborn are agreed on before they are written. Nothing is wrong with you or the idea: it keeps reviews '
      + 'small enough for one maintainer to read every line.',
    '',
  ];
  if (missing.includes('issue')) {
    parts.push('**It links no approved issue.** Please open an issue that says what you want to change and why '
      + '(the "Propose a change" form), or find the existing one. When the maintainer adds the `approved` label to it, '
      + 'put `Fixes #<number>` in this pull request\'s description (`Y2Linux #<number>` or `Y2Reborn #<number>` for an '
      + 'issue in the other repository): it opens again by itself, or after you edit the description once.');
  }
  if (missing.includes('size')) {
    parts.push(`**It changes ${lines} lines; the limit is ${MAX_LINES}** (recorded outputs, vendored code, lock files `
      + 'Markdown and skin folders are not counted). Please split it into pull requests that each do one thing.');
  }
  parts.push('', 'Until 1.0 the player\'s features are fixed: see '
    + `[the feature baseline](https://github.com/${OWNER}/Y2Linux/blob/main/docs/FEATURE-BASELINE.md) and `
    + `[how to contribute](https://github.com/${OWNER}/Y2Linux/blob/main/CONTRIBUTING.md).`);
  return parts.join('\n');
}

/** The comment once the pull request passes after all. */
function passedComment() {
  return `${MARK}\nThis pull request passes the contribution check now (approved issue and size), so it is open again `
    + 'for review. Thank you!';
}

function trustedLogins(text) {
  return (text || '').split('\n').map((line) => line.replace(/#.*/, '').trim().toLowerCase()).filter(Boolean);
}

async function trustedList(github, repo) {
  try {
    const file = await github.rest.repos.getContent({ ...repo, path: '.github/trusted-contributors.txt' });
    return trustedLogins(Buffer.from(file.data.content, 'base64').toString('utf8'));
  } catch (error) {
    if (error.status === 404) return [];
    throw error;
  }
}

async function approvedOf(github, keys) {
  const approved = [];
  for (const key of keys) {
    const [repo, number] = key.split('#');
    try {
      const issue = await github.rest.issues.get({ owner: OWNER, repo, issue_number: Number(number) });
      const isIssue = !issue.data.pull_request;
      if (isIssue && issue.data.labels.some((label) => (label.name || label) === APPROVED)) approved.push(key);
    } catch (error) {
      if (error.status !== 404 && error.status !== 410) throw error;
    }
  }
  return approved;
}

/** Check one pull request (as GitHub returns it) and close, comment or open it again. */
async function check({ github, repo, pr, trusted }) {
  if (pr.merged_at || Date.parse(pr.created_at) < Date.parse(GATE_SINCE)) return;
  const labels = pr.labels.map((label) => label.name);
  const association = pr.author_association;
  const maintainer = pr.user.type === 'Bot' || ['OWNER', 'MEMBER', 'COLLABORATOR'].includes(association);
  const files = await github.paginate(github.rest.pulls.listFiles, { ...repo, pull_number: pr.number, per_page: 100 });
  const lines = countedLines(files);
  const keys = linkedIssues(`${pr.title}\n${pr.body || ''}`, repo.repo);
  const verdict = decide({
    maintainer,
    trusted: trusted.includes(pr.user.login.toLowerCase()),
    prApproved: labels.includes(APPROVED),
    approvedIssues: await approvedOf(github, keys),
    lines,
  });
  const comments = await github.paginate(github.rest.issues.listComments, { ...repo, issue_number: pr.number, per_page: 100 });
  const ours = comments.find((c) => c.user.type === 'Bot' && c.body.includes(MARK));
  const say = async (body) => {
    if (ours) await github.rest.issues.updateComment({ ...repo, comment_id: ours.id, body });
    else await github.rest.issues.createComment({ ...repo, issue_number: pr.number, body });
  };
  if (!verdict.pass) {
    await say(comment(verdict.missing, lines, pr.user.login));
    if (!labels.includes(NEEDS_APPROVAL)) await github.rest.issues.addLabels({ ...repo, issue_number: pr.number, labels: [NEEDS_APPROVAL] });
    if (pr.state === 'open') await github.rest.pulls.update({ ...repo, pull_number: pr.number, state: 'closed' });
    return;
  }
  if (labels.includes(NEEDS_APPROVAL)) {
    await github.rest.issues.removeLabel({ ...repo, issue_number: pr.number, name: NEEDS_APPROVAL });
    if (pr.state === 'closed') await github.rest.pulls.update({ ...repo, pull_number: pr.number, state: 'open' });
    if (ours) await say(passedComment());
  }
}

/** Run for a pull request event, or for an issue that just got `approved` (its waiting pull requests). */
async function run({ github, context }) {
  const repo = context.repo;
  const trusted = await trustedList(github, repo);
  if (context.payload.pull_request) {
    const pr = (await github.rest.pulls.get({ ...repo, pull_number: context.payload.pull_request.number })).data;
    await check({ github, repo, pr, trusted });
    return;
  }
  // An issue got `approved`: look again at every pull request the gate is holding.
  const held = await github.paginate(github.rest.issues.listForRepo, {
    ...repo, state: 'all', labels: NEEDS_APPROVAL, per_page: 100,
  });
  for (const item of held.filter((i) => i.pull_request)) {
    const pr = (await github.rest.pulls.get({ ...repo, pull_number: item.number })).data;
    await check({ github, repo, pr, trusted });
  }
}

module.exports = {
  MAX_LINES, SMALL_LINES, linkedIssues, countedLines, decide, comment, trustedLogins, run,
};
