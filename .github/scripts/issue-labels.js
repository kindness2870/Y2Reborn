// Gives a new issue its topic label from its title: power, sound, wifi, update or performance. Only a title that
// clearly names one topic gets one; the maintainer's and the forms' labels are never removed. No dependencies; tested by
// Y2Linux's tests/test_issue_labels.py. Y2Linux and Y2Reborn carry the same file.

const TOPICS = {
  power: /\b(batter(y|ies)|bat+er+y|drain(s|ed|ing)?|charg(e|es|ed|er|ing)|deep sleep|sleep mode|suspend(s|ed)?|power(s|ed)? off)\b/i,
  sound: /\b(bluetooth|headphones?|headset|earbuds?|speakers?|ldac|aac|sbc|equali[sz]er|eq|volume|audio jack|no sound|sound quality|crackl\w*|stutter\w*)\b/i,
  wifi: /\b(wi-?fi|wlan|internet radio|hls|last\.?fm|scrobbl\w*|wpa[23]?)\b/i,
  update: /\b(install(ed|ing|ation)?(?! id)|flash(ed|ing)?|brick(ed)?|preparing storage|couldn'?t start|sp flash|updater|software update|system\.img|after updating|after (the|an|latest) update)\b/i,
  performance: /\b(lag(s|gy|ging)?|slow(ly|er|ness)?|freez(e|es|ing)|frozen|sluggish|stuck frames?)\b/i,
};
// Words that make a topic word mean something else.
const NOT = {
  power: /\b(icon|indicator|skin|display|widget|percentage display|quick menu|setting)s?\b/i,
  sound: /\b(audiobooks?|skin|dongle)s?\b/i,
  wifi: /\b(server|sync|app|skin)s?\b/i,
  update: /\b(skin|app|apk)s?\b/i,
  performance: /\b(slow scroll option|speed option)\b/i,
};
const KEPT = [...Object.keys(TOPICS), 'skin', 'app'];

/** The topic of a title, or null when none or more than one fits. */
function topic(title) {
  const found = Object.keys(TOPICS).filter((name) => TOPICS[name].test(title || '') && !NOT[name].test(title || ''));
  // How it runs says less than what it is about.
  const about = found.length > 1 ? found.filter((name) => name !== 'performance') : found;
  return about.length === 1 ? about[0] : null;
}

/** Run for a newly opened issue. */
async function run({ github, context }) {
  const issue = context.payload.issue;
  if (issue.labels.some((label) => KEPT.includes(label.name))) return;
  const label = topic(issue.title);
  if (!label) return;
  await github.rest.issues.addLabels({
    owner: context.repo.owner, repo: context.repo.repo, issue_number: issue.number, labels: [label],
  });
}

module.exports = { topic, run };
