// Questions that come up again and again, with their answer: similar-issues.js puts it into the comment on a new
// issue. Only settled answers belong here, and only words that rarely mean something else: a wrong answer is worse
// than none. Keep this file the same in Y2Linux and Y2Reborn; tests are in Y2Linux tests/test_similar_issues.py.

const DOCS = 'https://github.com/SchulzCode/Y2Linux/blob/main/docs';

const RELEASE = 'https://github.com/SchulzCode/Y2Linux/releases/latest';
const UPDATER = 'https://innioasis.app/guides/reborn-y2linux-y2.html';
const CUSTOM = 'Y2Linux is a completely custom system with its own drivers, so it does not rely on the manufacturer\'s code. That takes time, '
  + 'but it means faults can be fixed here';
const READ = 'This is an automatic answer, so it may miss your point. A person reads every report, so please leave the issue open until it is solved.';

// Old work items ("Y2B-230 — …"), wishes and proposals are about the subject, but nobody is stuck.
const WISH = /\by2[a-z]-\d+|\b(feature|request|proposal|idea|findings|contract|archive|support for)\b/;
const NO_START = new RegExp("preparing storage|setting up storage|\\bbrick(ed|ing)?\\b|\\bboot ?loop|rescue screen|stuck (on|at|in) (the )?(logo|boot)"
  + "|\\b(player|device|reborn|y2linux|y2|it)\\b.{0,12} (could ?n.?t|can ?not|can.?t|won.?t|does ?n.?t|not) (start|boot|turn on)(?! (play|sync|scan|download))"
  + "|^could ?n.?t start\\b");
const INSTALL = /\b(flash(ed|ing)?|sp flash tool|install(ing|ation|ed)?|innioasis updater|updater ce|unbrick\w*|back to stock|system\.img)\b/;
const OTHER_THING = /\b(apps?|skins?|games?|themes?|install id|screen flash\w*|flashing (screen|light)|battery|charg\w*|playback)\b/;
const DRAIN = /\bdrain\w*|\bbattery\b.*\b(dies|dying|dead|empty|fast|quick\w*|overnight)\b|\bbattery life\b/;

const ANSWERS = [
  {
    id: 'no-start',
    fits: (title, text, form) => !WISH.test(title) && !/\bplayback\b/.test(title)
      && (NO_START.test(title) || /^no\b/.test(form('Does the player start now?'))),
    end: READ,
    text: [
      '**Your player can almost certainly be saved.** Installing Y2Linux never writes to the preloader or LK, the Y2\'s own bootloaders. '
        + 'They are what flashing needs, so it normally still works when the screen stays black.',
      '',
      `1. **Install the [newest version](${RELEASE}) again.** Older versions had start problems that are fixed now, for example with another `
        + "memory chip (Beta 9.3.32) or another firmware's partition table (Beta 9.3.72).",
      `   - **[Innioasis Updater](${UPDATER}):** choose Y2, then Reborn (Y2Linux).`,
      '   - **SP Flash Tool:** choose **Download Only** and load `MT6582_Android_scatter.txt` from the first-install zip. All four rows have to be '
        + 'ticked: BOOTIMG, RECOVERY, ANDROID and USRDATA.',
      '   - This resets your settings and library; your music stays. Copy `system.img` again afterwards for Wi-Fi and Bluetooth.',
      '2. **Still stuck?** Restore the original firmware (3.2.0 or 3.2.8), **start it once**, then install Y2Linux again. This has worked for others. '
        + '**Android has to format Internal Storage, which erases the music on it.**',
      '3. **Nothing on the screen, or flashing stops halfway?** Charge it for 2 to 3 hours on a wall charger. Then use another cable and a USB port directly on '
        + 'the computer, and connect the player while it is switched off.',
      '',
      '**What the code at the bottom of "Couldn\'t Start" means** (since Beta 9.3.72):',
      '',
      '| Code | What stopped | Try |',
      '| --- | --- | --- |',
      '| `S1` | the system or data partition was not found | all four rows again, then step 2 |',
      '| `S2` | the data partition is damaged | an install that also writes USRDATA |',
      '| `S3`, `U1` | the system is damaged, or an update did not finish | install again |',
      '| `B1`, `T1` | an early step failed or took too long | hold Power for 10 seconds and start again |',
      '| `R1` | the system runs, but Reborn did not start | connect it to a computer and attach the file from `Error Reports` |',
      '',
      `More: [first boot](${DOCS}/INSTALL.md#first-boot), [going back to stock](${DOCS}/INSTALL.md#going-back-to-stock).`,
      '',
      '**Please add here, if it is missing:** the code or a photo of the screen, the version, and whether Classy, Solar, Rockbox or another '
        + 'firmware was ever on this player.',
      '',
      `**Please don't give up on Reborn yet.** ${CUSTOM}. Several start problems were solved only because somebody reported them, and yours may help the `
        + 'next person.',
    ],
  },
  {
    id: 'battery',
    fits: (title, text, form) => !WISH.test(title) && (DRAIN.test(title) || /battery drains too fast/.test(form('What is wrong?'))),
    end: READ,
    text: [
      '**Thank you for reporting this. Battery reports have helped to find and fix many bugs.**',
      '',
      '1. **Update first:** Settings → System → Software Update. Several causes are fixed: sleep that was refused after a start on a phone charger '
        + '(Beta 9.3.66), one failed sleep that blocked all later ones (9.3.72), and too much use without the Wi-Fi and Bluetooth firmware (9.3.76).',
      '2. **Test one night without the cable.** Stop the music, turn the screen off, and write down the time and the battery % before and after.',
      '3. **Still too much?** The next morning, **before you restart it**, choose Settings → System → Error Reports → **Send Report Now**, and write your '
        + '**Install ID** here. No Wi-Fi? Use **Save Report** and attach the file.',
      '',
      '| Asleep | Estimated current | What it means |',
      '| --- | --- | --- |',
      '| up to about 1 % an hour | 1 to 13 mA | normal, usually well below 1 % |',
      '| 2 to 3 % an hour | 25 to 36 mA | it sleeps, but uses too much. Known on some players, and the cause is still open: your report helps here |',
      '| 4 % an hour or more | about 60 mA | it probably never went to sleep. The report shows what refused it |',
      '',
      'The report shows every attempt to sleep, what refused it, and the battery voltage before and after. It has no song titles, Wi-Fi names or passwords '
        + `([what is in it](${DOCS}/ERROR-REPORTS.md)).`,
      '',
      '**Please also say** whether it drains asleep, while playing or switched off, and whether Wi-Fi, Bluetooth or an SD card was in use.',
      '',
      `More: [battery guide](${DOCS}/BATTERY.md).`,
      '',
      `**It keeps getting better.** ${CUSTOM}, and every report makes it better for everybody.`,
    ],
  },
  {
    id: 'computer',
    // A Mac or MTP in the title; or Finder or an MTP app in the text, when the title is about the connection.
    // Not faults of another kind that only happened with a Mac or over USB.
    fits: (title, text) => !/\b(apps?|firmware|flash\w*|build|install\w*|errors?|stuck|suspend|sleep\w*|crash\w*)\b/.test(title)
      && (/\b(mac|macs|macbook|macos|imac|finder|mtp|openmtp|mass storage)\b/.test(title)
        || (/\b(finder|openmtp|mass storage)\b/.test(text)
          && /\b(storage|usb|transfer|copy|mount|add(ing)? music|drive|disk|computer)\b/.test(title))),
    text: [
      '**Getting music onto the player from a computer**',
      '',
      '| Way | Reaches | What you need |',
      '| --- | --- | --- |',
      '| **Use SD card as a USB drive** | SD card (FAT32 or exFAT) | nothing: it opens in Finder or Explorer like a USB stick |',
      '| **USB cable (MTP)** | Internal Storage and SD card | Windows and Linux: nothing. Mac: an app such as [OpenMTP](https://openmtp.ganeshrvel.com/) |',
      '| **Wi-Fi Share** | Internal Storage and SD card | a browser on the same Wi-Fi |',
      '',
      '- **On a Mac, the SD card is the easiest way.** Turn on **Settings → Music & Storage → Storage → Use SD card as a USB drive** (*SD Card as a USB Stick* before Beta 10.2.2), '
        + 'then unplug the cable and plug it in again. Eject the drive on the computer before you unplug it.',
      "- **Internal Storage never shows up in Finder.** It uses ext4, which survives a sudden power loss but which macOS can't "
        + "read, and Finder doesn't support MTP.",
      "- **Nothing shows up at all?** Try another cable (some only charge), connect without a hub, close other programs that "
        + 'use the player, and restart the player and the computer.',
      '',
      `More: [storage guide](${DOCS}/STORAGE.md), [Wi-Fi Share guide](${DOCS}/WIFI-SHARE.md).`,
    ],
  },
  {
    id: 'install',
    fits: (title, text, form) => !WISH.test(title) && !OTHER_THING.test(title)
      && (INSTALL.test(title) || /^(first install|adding the wi-fi|going back to stock)/.test(form('What were you doing?'))),
    end: READ,
    text: [
      '**Installing Y2Linux, step by step**',
      '',
      `- **Easiest:** [Innioasis Updater](${UPDATER}), for Windows, Mac and Linux. Choose Y2, then Reborn (Y2Linux), and connect the switched-off player `
        + 'when it asks.',
      `- **SP Flash Tool v5.2032** (Windows and Linux): use **Download Only** and the scatter file from the [first-install zip](${RELEASE}), not the stock one. `
        + 'Tick only BOOTIMG, RECOVERY, ANDROID and USRDATA. **Never use "Format All + Download" or "Firmware Upgrade":** they can erase the calibration of '
        + 'your player.',
      '- **It stops halfway, or the player is not found?** Try another cable and a USB port directly on the computer, charge the player, and switch it off before '
        + 'you connect it.',
      '- **No Wi-Fi or Bluetooth?** Restart once, then copy `system.img` from the Innioasis package (3.2.0 or 3.2.8) into **Internal Storage → Firmware**. '
        + 'The player takes the five radio files it needs, checks each one and deletes its copy. The unpacked file needs up to 860 MB; the `Firmware` folder of an '
        + 'SD card works too.',
      '- **Already installed?** Updates come over Wi-Fi. From a computer, `MT6582_preserve_data_scatter.txt` keeps your settings (only BOOTIMG and ANDROID ticked).',
      `- **Want to go back?** [Restore the original firmware](${DOCS}/INSTALL.md#going-back-to-stock). Copy your music to a computer first.`,
      '',
      `More: [install guide](${DOCS}/INSTALL.md), [how updates work](${DOCS}/RECOVERY-AND-UPDATES.md).`,
      '',
      '**Please add here, if it is missing:** the last thing the tool and the player showed (a photo helps most), the versions, and your computer.',
      '',
      `**Please don't give up on Reborn yet.** ${CUSTOM}. Several install problems were solved because somebody reported them, and we'll gladly help you get it running.`,
    ],
  },
  {
    id: 'cartridge',
    fits: (title) => /\b(cartridge|emulator|game ?boy)\b/.test(title)
      && /\b(controls?|buttons?|keys?|d-?pad|exit|leave|quit|close|get out|go back|menu|start|select|volume|remap\w*|how)\b/.test(title)
      && !/\b(crash\w*|install\w*|sd card|make|making|build|building|sdk)\b/.test(title),
    text: [
      '**The controls of Cartridge (Game Boy games)**',
      '',
      '| On the player | In the game |',
      '| --- | --- |',
      "| Press the wheel's edges (don't turn it) | Up, right, down, left |",
      '| Centre button | A |',
      '| Volume + | B |',
      '| Volume –, short press | Start |',
      '| Volume –, held | Select |',
      "| **Power, held for 1 second** | **Menu:** volume, speed, save state, and the way out |",
      '',
      "- **Leaving:** hold Power for one second and choose **Library**; hold Power again and you are back in Reborn. Holding Back doesn't leave Cartridge, "
        + 'because Back is Up in the game.',
      '- **Trying the buttons:** hold Power, then choose **Controls**. Each button shows what it does.',
      '- **Why so?** It is hard to put the controls of a Game Boy on this player: a game needs eight buttons, often several at once, and the Y2 has seven to '
        + 'give, because Power stays free for the menu. So Volume – does two jobs.',
      '',
      `This is Cartridge 2, which needs Beta 10.3 or newer. More: [Cartridge guide](${DOCS}/CARTRIDGE.md).`,
    ],
  },
  {
    id: 'making-apps',
    fits: (title) => !/\b(disappear\w*|crash\w*|errors?|stuck|won't|doesn't)\b/.test(title)
      && (/\b(y2app|sdk)\b/.test(title)
        || (/\bapps?\b/.test(title)
          && /\b(make|making|build|building|develop\w*|create|creating|write|writing|submit\w*|let|allow|permissions?|api)\b/.test(title))),
    text: [
      '**Making an app**',
      '',
      `- [What makes a good app](${DOCS}/developer/APP-STANDARD.md): what we look for. In short: it works for everybody, not only with `
        + 'your own server or account; it is set up on the player alone; what belongs to one service is in one file, so others can follow; '
        + "and it uses the SDK's pages and leaves playing to Reborn.",
      `- [Make an app](${DOCS}/developer/APP-GUIDE.md): the SDK, from an empty folder to the store.`,
      `- [Sync apps](${DOCS}/developer/SYNC-APPS.md): apps that bring music from a server.`,
      '',
      '`y2app check` tells you what the store would send back, and gives hints from the standard.',
      '',
      '**Is something missing in the SDK?** Then please add here, if it is not there yet: what the app does for people, which services it '
        + 'works with, and what it cannot do today.',
    ],
  },
  {
    id: 'apps',
    fits: (title) => /\bapps?\b/.test(title)
      && /\b(home|menu|drawer|find|where|entry|open)\b/.test(title)
      && !/\b(disappear\w*|crash\w*|errors?|stuck|won't|doesn't|install\w*)\b/.test(title),
    text: [
      '**Opening your apps**',
      '',
      '**Hold Back for about a second on Home.** Apps run beside Reborn, so they have their own place and are not in the main menu.',
      '',
      'To open them with a single press instead: **Settings → Buttons & Wheel → Buttons → In Menus**, pick a button, then '
        + '**Press**, and choose **App Drawer**. Go back to **Buttons**, choose **Save Changes**, then **Keep**.',
      '',
      `More: [apps guide](${DOCS}/APPS.md).`,
    ],
  },
  {
    id: 'language',
    fits: (title) => /\b(languages?|translations?|translate|locali[sz]ation)\b/.test(title),
    text: [
      '**Other languages**',
      '',
      'Menus in other languages will come in a later update, but have no priority right now.',
    ],
  },
];

/** What the author wrote: without the form's headings, tick boxes and empty answers. */
function written(body) {
  return (body || '').split('\n')
    .filter((line) => !/^\s*(###|- \[[ x]\]|_No response_)/i.test(line))
    .join('\n');
}

/** What was chosen or written under a heading of the form, in lower case; "" without it. */
function under(body, heading) {
  const parts = (body || '').replace(/\r/g, '').split(/^### /m);
  const part = parts.find((one) => one.startsWith(`${heading}\n`)) || '';
  return part.slice(heading.length).trim().toLowerCase();
}

/** The answer that fits an issue, or null. The first one wins. */
function answer(title, body) {
  const [name, text] = [(title || '').toLowerCase().replace(/’/g, "'"), written(body).toLowerCase()];
  return ANSWERS.find((known) => known.fits(name, text, (heading) => under(body, heading))) || null;
}

module.exports = { ANSWERS, answer };
