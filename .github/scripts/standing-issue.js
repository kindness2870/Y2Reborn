// One issue that stands for one state: opened when something is wrong, its text kept current while it stays wrong, closed
// when it is well again. Used for "main is red" and the weekly checks, so a fault is seen once and not once per run.
// No dependencies; tested by Y2Linux's tests/test_standing_issue.py. Y2Linux and Y2Reborn carry the same file.

/** `problem` is the issue's text, or null when all is well. `name` tells the standing issues apart. */
async function report({ github, repo, name, title, problem, well }) {
  const mark = `<!-- standing-issue: ${name} -->`;
  const open = await github.paginate(github.rest.issues.listForRepo, {
    ...repo, state: 'open', creator: 'github-actions[bot]', per_page: 100,
  });
  const issue = open.find((candidate) => (candidate.body || '').startsWith(mark));
  if (problem === null) {
    if (!issue) return 'well';
    await github.rest.issues.createComment({ ...repo, issue_number: issue.number, body: well });
    await github.rest.issues.update({ ...repo, issue_number: issue.number, state: 'closed' });
    return 'closed';
  }
  const body = `${mark}\n${problem}`;
  if (!issue) {
    await github.rest.issues.create({ ...repo, title, body });
    return 'opened';
  }
  if (issue.body !== body) await github.rest.issues.update({ ...repo, issue_number: issue.number, body });
  return 'updated';
}

/** After a finished run on main: say which jobs failed, or that it is green again. */
async function mainBranch({ github, context }) {
  const run = context.payload.workflow_run;
  if (!['success', 'failure', 'timed_out', 'startup_failure'].includes(run.conclusion)) return null;
  const repo = context.repo;
  // A slow old run must not speak for a newer one.
  const newest = await github.rest.actions.listWorkflowRuns({
    ...repo, workflow_id: run.workflow_id, branch: run.head_branch, status: 'completed', per_page: 1,
  });
  if (newest.data.workflow_runs[0] && newest.data.workflow_runs[0].run_number > run.run_number) return null;
  let problem = null;
  if (run.conclusion !== 'success') {
    const jobs = await github.paginate(github.rest.actions.listJobsForWorkflowRun, { ...repo, run_id: run.id, per_page: 100 });
    const failed = jobs.filter((job) => job.conclusion && !['success', 'skipped'].includes(job.conclusion)).map((job) => {
      const step = (job.steps || []).find((candidate) => candidate.conclusion === 'failure');
      return `- [${job.name}](${job.html_url})${step ? `: ${step.name}` : ''}`;
    });
    problem = [
      `**${run.name}** fails on \`${run.head_branch}\` since or before ${run.head_sha.slice(0, 10)} ([run](${run.html_url})).`,
      '', ...(failed.length ? failed : [`- The run ended with \`${run.conclusion}\` before a job started.`]),
      '', 'This issue closes by itself when the next run passes.',
    ].join('\n');
  }
  return report({
    github, repo, name: `main ${run.name}`, title: `The main branch fails its checks (${run.name})`, problem,
    well: `Green again with ${run.head_sha.slice(0, 10)} ([run](${run.html_url})).`,
  });
}

module.exports = { report, mainBranch };
