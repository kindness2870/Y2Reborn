//! Settings and its pages: grouped cards, switches, pickers and the radios
//! (the password is typed on `keyboard`).
use crate::{
    canvas::{Canvas, Icon, Moving},
    components,
    pages::{self, Page},
    screens::{screen_title, wrap_lines},
    text::{self, Face},
    theme::{alpha, color, mix, HEIGHT, WIDTH},
    Item, RowKind, Ui,
};
use reborn_core::{platform::UpdatePhase, AppModel, Screen, Track};

pub fn screen(c: &mut Canvas, ui: &Ui, m: &AppModel, tracks: &[Track], interactive: bool) {
    let page = pages::page(ui, m, tracks);
    components::status_bar(c, ui, m, &screen_title(m), true);
    let focus = m.navigation.focus.min(page.rows.len().saturating_sub(1));
    match m.screen {
        Screen::Settings => crate::views_places::root(c, ui, m, tracks, &page, interactive),
        _ if crate::views_places::in_halves(m, &page) => {
            crate::views_places::halves(c, ui, m, tracks, &page, interactive)
        }
        Screen::Theme => crate::views_store::screen(c, ui, m, &page, focus, interactive),
        Screen::Storage => {
            crate::views_storage::screen(c, ui, m, tracks, &page, focus, interactive)
        }
        Screen::Update if m.navigation.filter == pages::SOFTWARE_UPDATE => update(c, ui, m, &page),
        Screen::ErrorReports if pages::report_preparing(m).is_some() => report_progress(c, ui, m),
        Screen::LastFm if ui.lastfm.approval.is_some() => {
            sign_in_code(c, ui, &page, focus, interactive)
        }
        Screen::SettingsLibrary if !ui.share.address.is_empty() => {
            share_code(c, ui, &page, focus, interactive)
        }
        Screen::Customize if crate::buttons_page::face(m).is_some() => {
            crate::views_buttons::face(c, ui, m, &page, focus, interactive)
        }
        _ => group_page(c, ui, m, &page, focus, interactive, 38.),
    }
}

// --------------------------------------------------------------- last.fm

const QR_DARK: u32 = 0x010101FF;
const QR_LIGHT: u32 = 0xFEFEFEFF;

/// The Last.fm sign-in: the approval address as a QR code beside the steps,
/// Cancel below.
fn sign_in_code(c: &mut Canvas, ui: &Ui, page: &Page, focus: usize, interactive: bool) {
    let Some(url) = &ui.lastfm.approval else {
        return;
    };
    let code = ui
        .lastfm
        .code
        .clone()
        .or_else(|| crate::qr::encode(url.as_bytes()));
    let lines = [
        "1  Scan the code",
        "   with your phone.",
        "2  Allow Y2Reborn.",
        "3  Sign-in finishes",
        "   automatically.",
    ];
    let text = lines.map(|line| (line, Face::R13, color::MUTED));
    code_page(
        c,
        code,
        236.,
        "Sign in to Last.fm",
        &text,
        page,
        interactive && focus == 0,
    );
}

/// Wi-Fi Share: the address as a QR code, the address and the code in letters beside it, Stop
/// Sharing below.
fn share_code(c: &mut Canvas, ui: &Ui, page: &Page, focus: usize, interactive: bool) {
    let share = &ui.share;
    let address = share.address.trim_start_matches("http://");
    let spaced = format!(
        "{} {}",
        &share.code[..3.min(share.code.len())],
        &share.code[3.min(share.code.len())..]
    );
    let activity = page.rows.first().map_or("", |row| row.secondary.as_str());
    let text = [
        ("Scan the code, or open", Face::R13, color::MUTED),
        (address, Face::S17, color::TEXT),
        ("on the same Wi-Fi.", Face::R13, color::MUTED),
        ("", Face::R13, color::MUTED),
        ("Then enter the code", Face::R13, color::MUTED),
        (spaced.as_str(), Face::S25, color::ACCENT),
        (activity, Face::R13, color::SUCCESS),
    ];
    let code = crate::qr::encode(share.address.as_bytes());
    code_page(
        c,
        code,
        208.,
        "Copy music over Wi-Fi",
        &text,
        page,
        interactive && focus == 0,
    );
}

/// A QR code at the page's left, at most `room` wide; how wide it became.
pub(crate) fn qr_code(c: &mut Canvas, code: &crate::qr::Code, room: f32) -> f32 {
    let module = (room / (code.size as f32 + 8.)).floor().max(2.);
    let side = module * (code.size as f32 + 8.);
    let (x0, y0) = (24., 46.);
    // Near-black and near-white: a skin's palette remap changes pure
    // black and white, and a phone needs the contrast.
    c.rrect(x0, y0, side, side, 10., QR_LIGHT);
    let inner = x0 + module * 4.;
    let top = y0 + module * 4.;
    for y in 0..code.size {
        let mut x = 0;
        while x < code.size {
            if !code.dark(x, y) {
                x += 1;
                continue;
            }
            let start = x;
            while x < code.size && code.dark(x, y) {
                x += 1;
            }
            c.rect(
                inner + start as f32 * module,
                top + y as f32 * module,
                (x - start) as f32 * module,
                module,
                QR_DARK,
            );
        }
    }
    side
}

/// A QR code on the left (at most `room` wide: a short address has few, large modules, and the
/// text starts at 240), a title and lines on the right, the page's first row as a button below.
fn code_page(
    c: &mut Canvas,
    code: Option<crate::qr::Code>,
    room: f32,
    title: &str,
    lines: &[(&str, Face, u32)],
    page: &Page,
    selected: bool,
) {
    if let Some(code) = code {
        qr_code(c, &code, room);
    }
    let tx = 240.;
    let mut y = 58.;
    c.text(tx, y, title, Face::S17, color::TEXT);
    y += 30.;
    for (line, face, tint) in lines {
        let tall = matches!(face, Face::S25 | Face::S17);
        if tall {
            y += 6.;
        }
        c.text(tx, y, line, *face, *tint);
        y += if tall { 26. } else { 20. };
    }
    if let Some(cancel) = page.rows.first() {
        let by = HEIGHT - 66.;
        if selected {
            components::focus_row(c, 14., by, WIDTH - 28., 44.);
        }
        c.text_mid(
            30.,
            by + 22.,
            200.,
            &cancel.label,
            if selected { Face::S17 } else { Face::R17 },
            color::TEXT,
        );
    }
}

// ----------------------------------------------------------- grouped rows

/// Draw `rows` straight on the screen from `top`, as every list (Y2Reborn #74: rows in a card
/// slid inside it while the card stood still); returns their bottom edge. `first` is the index of
/// the first row in the page, for focus.
fn group(
    c: &mut Canvas,
    ui: &Ui,
    rows: &[Item],
    first: usize,
    focus: usize,
    interactive: bool,
    top: f32,
) -> f32 {
    let accent = ui.accent();
    let h = 50.;
    for (i, row) in rows.iter().enumerate() {
        let y = top + 2. + i as f32 * h;
        let selected = interactive && first + i == focus && row.enabled;
        if selected {
            components::focus_row(c, 10., y + 1., WIDTH - 26., h - 2.);
        } else if i + 1 < rows.len() && !(interactive && first + i + 1 == focus) {
            c.rect(28., y + h - 1., WIDTH - 52., 1., color::RULE);
        }
        let face = if selected { Face::S15 } else { Face::R15 };
        let tint = if row.enabled { color::TEXT } else { color::DIM };
        let cy = y + h / 2.;
        match row.kind {
            RowKind::Toggle(on) => {
                // A short note left of the switch ("Moving", "No books yet": Y2Reborn #195).
                let value = text::fit(Face::R11, &row.secondary, 150.);
                let mut room = 300.;
                if !value.is_empty() {
                    let right = WIDTH - 82.;
                    room = f32::min(room, right - 28. - text::width(Face::R11, &value) - 16.);
                    c.text_mid_right(right, cy, &value, Face::R11, color::MUTED);
                }
                c.text_mid(28., cy, room, &row.label, face, tint);
                components::toggle(c, WIDTH - 24., cy, on);
            }
            RowKind::Check(on) => {
                // A short value (a zone's region and offset) left of the check.
                let value = text::fit(Face::R11, &row.secondary, 150.);
                let mut room = 340.;
                if !value.is_empty() {
                    room -= text::width(Face::R11, &value) + 16.;
                    c.text_mid_right(WIDTH - 52., cy, &value, Face::R11, color::MUTED);
                }
                c.text_mid(28., cy, room, &row.label, face, tint);
                if on {
                    components::check(c, WIDTH - 32., cy, accent);
                }
            }
            RowKind::Chevron | RowKind::Plain => {
                let value = text::fit(Face::R11, &row.secondary, 170.);
                let right = if row.kind == RowKind::Chevron {
                    WIDTH - 40.
                } else {
                    WIDTH - 28.
                };
                let reserve = text::width(Face::R11, &value) + 16.;
                c.text_mid(28., cy, right - 28. - reserve, &row.label, face, tint);
                c.text_mid_right(right, cy, &value, Face::R11, color::MUTED);
                if row.kind == RowKind::Chevron {
                    components::chevron(c, WIDTH - 22., cy);
                }
            }
        }
    }
    top + rows.len() as f32 * h + 4.
}

/// The room a page's hint takes at the bottom of the screen.
fn hint_height(page: &Page) -> f32 {
    page.status.as_ref().map_or(0., |status| {
        12. + 15. * wrap_lines(status, 420., Face::R11, 2).len() as f32
    })
}

pub(crate) fn hint(c: &mut Canvas, page: &Page) {
    if let Some(status) = &page.status {
        let lines = wrap_lines(status, 420., Face::R11, 2);
        let mut y = HEIGHT - 12. - 15. * lines.len() as f32;
        for line in lines {
            c.text_center(
                240.,
                y + Face::R11.mid_offset(),
                &line,
                Face::R11,
                color::DIM,
            );
            y += 15.;
        }
    }
}

/// A plain page: optional empty or info state, then grouped rows.
pub(crate) fn group_page(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    page: &Page,
    focus: usize,
    interactive: bool,
    top: f32,
) {
    let mut y = top;
    if let Some(h) = &page.hero {
        y = components::empty_state(c, y + 58., hero_mark(m), &h.title, &h.body) + 10.;
    }
    for (label, value) in &page.facts {
        c.text_mid(28., y + 12., 150., label, Face::R13, color::MUTED);
        c.text_mid_right(
            WIDTH - 28.,
            y + 12.,
            &text::fit(Face::R13, value, 270.),
            Face::R13,
            color::TEXT,
        );
        y += 30.;
    }
    group_rows(c, ui, m, page, focus, interactive, y);
    hint(c, page);
}

/// A page's grouped rows from `y` down to its hint, scrolled when they don't fit.
pub(crate) fn group_rows(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    page: &Page,
    focus: usize,
    interactive: bool,
    y: f32,
) {
    if page.rows.is_empty() {
        return;
    }
    // As every list (8.37): the rows keep their place until the focus
    // reaches an edge, then glide one row (it moved on every step back).
    // They reach down to the hint under them, or the screen's edge.
    let bottom = HEIGHT - 6. - hint_height(page);
    let visible = (((bottom - y) / 50.).floor() as usize).max(1);
    let start = ui.group_window(m, focus, visible, page.rows.len());
    let end = (start + visible).min(page.rows.len());
    let rows_at = c.draw.len();
    group(c, ui, &page.rows[start..end], start, focus, interactive, y);
    c.mark_moving(Moving::List {
        start: rows_at,
        end: c.draw.len(),
        top: y,
        bottom: y + visible as f32 * 50. + 4.,
        row_h: 50.,
        first: start,
    });
    let count = page.rows.len();
    components::scroll_rail(
        c,
        y + 4.,
        visible as f32 * 50. - 4.,
        start,
        count,
        visible,
        ui.accent(),
    );
}

/// The mark of a page's empty or info state: the screen's own icon.
pub(crate) fn hero_mark(m: &AppModel) -> components::Mark {
    use components::Mark;
    match m.screen {
        Screen::Wifi => Mark::Icon(Icon::Wifi),
        Screen::Bluetooth => Mark::Icon(Icon::Bluetooth),
        Screen::PcTransfer => Mark::Icon(Icon::Usb),
        Screen::NowPlaying => Mark::Icon(Icon::Note),
        Screen::Battery => Mark::Icon(Icon::Bolt),
        Screen::Update | Screen::About => Mark::Icon(Icon::Download),
        Screen::Storage | Screen::SettingsLibrary => Mark::Icon(Icon::Drive),
        Screen::Radio | Screen::RadioStations | Screen::RadioCategories | Screen::RadioInfo => {
            Mark::Icon(Icon::Broadcast)
        }
        _ => Mark::Icon(Icon::Info),
    }
}

/// A headline and explanation, left-aligned; returns the y below them.
pub fn message(c: &mut Canvas, title: &str, body: &str, y: f32) -> f32 {
    let mut cy = y + 14.;
    for line in text::wrap(Face::S20, title, 432., 2) {
        c.text(
            24.,
            cy + Face::S20.mid_offset(),
            &line,
            Face::S20,
            color::TEXT,
        );
        cy += 26.;
    }
    if !body.is_empty() {
        cy += 2.;
        for line in text::wrap(Face::R13, body, 432., 3) {
            c.text(
                24.,
                cy + Face::R13.mid_offset(),
                &line,
                Face::R13,
                color::MUTED,
            );
            cy += 19.;
        }
    }
    cy
}

// ---------------------------------------------------------------- updates

/// Where the update is: Download, Check, Install (the restart). Steps done
/// carry a check, the current one the accent, the rest wait dimmed.
pub(crate) fn steps(c: &mut Canvas, current: usize, accent: u32) {
    named_steps(c, ["Download", "Check", "Install"], current, accent);
}

fn named_steps(c: &mut Canvas, names: [&str; 3], current: usize, accent: u32) {
    let (y, gap) = (64., 120.);
    let x0 = 240. - gap;
    for i in 0..2 {
        let tint = if i < current {
            color::TEXT
        } else {
            color::RULE
        };
        c.rect(x0 + i as f32 * gap + 12., y - 1., gap - 24., 2., tint);
    }
    for (i, name) in names.iter().enumerate() {
        let x = x0 + i as f32 * gap;
        let (dot, label) = match i.cmp(&current) {
            std::cmp::Ordering::Less => (color::TEXT, color::MUTED),
            std::cmp::Ordering::Equal => (accent, color::TEXT),
            std::cmp::Ordering::Greater => (color::GLASS_STRONG, color::DIM),
        };
        c.disc(x, y, 7., dot);
        if i < current {
            c.icon(Icon::Check, x, y, 11., color::INK);
        }
        let face = if i == current { Face::S13 } else { Face::R13 };
        c.text_center(x, y + 22. + face.mid_offset(), name, face, label);
    }
}

/// The running download (OTA-48): which step, a bar that glides between the
/// platform's reports, how much, how fast and how long. Before the first
/// report a short segment sweeps the track.
fn download_progress(
    c: &mut Canvas,
    ui: &Ui,
    live: Option<&reborn_core::platform::DownloadLive>,
    accent: u32,
    cancel: bool,
) {
    let verifying = live.is_some_and(|l| l.verifying);
    // Step 3 is the restart to install (`views_system::installing`). The title names the release
    // (Y2Reborn #192) when it fits.
    let (named, generic) = if verifying {
        ("Verifying", "Verifying update")
    } else {
        ("Downloading", "Downloading update")
    };
    let title = live
        .and_then(|l| l.release.as_deref())
        .map(|release| format!("{named} {}", crate::pages::short_version(release)))
        .filter(|title| text::width(Face::S20, title) <= WIDTH - 40.)
        .unwrap_or_else(|| generic.to_owned());
    steps(c, usize::from(verifying), accent);
    c.text_center(
        240.,
        128. + Face::S20.mid_offset(),
        &title,
        Face::S20,
        color::TEXT,
    );
    let (x, y, w, h) = (60., 208., 360., 10.);
    c.rrect(x, y, w, h, h / 2., color::TRACK);
    match live {
        Some(l) => {
            let fill = ui.download_fill(l.fraction(), verifying);
            // The number counts with the bar instead of jumping with each
            // report; it reads the report once the bar has caught up.
            let shown = if l.fraction() - fill < 0.004 {
                l.fraction()
            } else {
                fill
            };
            let percent = (shown * 100.).floor() as u32;
            c.text_center(
                240.,
                172. + Face::S36.mid_offset(),
                &format!("{percent}%"),
                Face::S36,
                color::TEXT,
            );
            let lit = (w * fill).round();
            if lit >= h {
                c.rrect(x, y, lit, h, h / 2., accent);
                // A bright head where the bar grows.
                c.glow(x + lit - h / 2., y + h / 2., 14., 9., alpha(accent, 150));
                c.disc(
                    x + lit - h / 2.,
                    y + h / 2.,
                    h / 2. - 1.,
                    mix(accent, color::TEXT, 0.55),
                );
                // A soft highlight runs along the filled part: it is alive.
                // It fades in and out at the ends instead of jumping back.
                if lit > 48. {
                    let t = ui.spin_phase();
                    let sx = x + 20. + (lit - 40.) * t;
                    let a = (std::f32::consts::PI * t).sin();
                    c.glow(sx, y + h / 2., 22., 5., alpha(0xFFFFFFFF, (110. * a) as u8));
                }
            }
            let (detail, hint) = if verifying {
                (
                    crate::pages::VERIFY_DOWNLOAD.to_owned(),
                    l.seconds_left
                        .map(time_left)
                        .unwrap_or_else(|| "This takes a few seconds.".to_owned()),
                )
            } else {
                (
                    match l.speed_bytes_per_s {
                        Some(speed) => format!(
                            "{} of {} MB · {}",
                            megabytes(l.bytes_done),
                            megabytes(l.bytes_total),
                            rate(speed)
                        ),
                        None => format!(
                            "{} of {} MB",
                            megabytes(l.bytes_done),
                            megabytes(l.bytes_total)
                        ),
                    },
                    l.seconds_left.map(time_left).unwrap_or_default(),
                )
            };
            c.text_center(
                240.,
                242. + Face::R13.mid_offset(),
                &detail,
                Face::R13,
                color::MUTED,
            );
            c.text_center(
                240.,
                261. + Face::R13.mid_offset(),
                &hint,
                Face::R13,
                color::DIM,
            );
        }
        None => {
            // Connecting: no size yet.
            let seg = 72.;
            // Back and forth, easing at each end.
            let t = ui.spin_phase();
            let swing = 0.5 - 0.5 * (std::f32::consts::TAU * t).cos();
            c.rrect(x + (w - seg) * swing, y, seg, h, h / 2., accent);
            c.text_center(
                240.,
                172. + Face::S20.mid_offset(),
                "Connecting…",
                Face::S20,
                color::MUTED,
            );
            c.text_center(
                240.,
                242. + Face::R13.mid_offset(),
                "Keep Wi-Fi on.",
                Face::R13,
                color::MUTED,
            );
        }
    }
    if cancel {
        // The only control while the update runs: it is always the focus.
        components::empty_button(c, 300., "Cancel", true);
    }
}

/// *Send Report Now* or *Save Report* running (Y2Linux 1.0 Beta 8.10): the
/// same steps, number and gliding bar as the update download, fed by the
/// platform's live record. Before its first record a segment sweeps the track.
fn report_progress(c: &mut Canvas, ui: &Ui, m: &AppModel) {
    use reborn_core::platform::ReportStep;
    let accent = ui.accent();
    let saving = match m.platform.busy {
        Some(reborn_core::PlatformTask::ReportSave(to)) => Some(to),
        _ => None,
    };
    let live = m.platform.report;
    let step = live.map_or(0, |l| match l.step {
        ReportStep::Collect => 0,
        ReportStep::Clean => 1,
        ReportStep::Finish => 2,
    });
    named_steps(
        c,
        [
            "Collect",
            "Clean",
            if saving.is_some() { "Save" } else { "Send" },
        ],
        step,
        accent,
    );
    let title = match (step, saving) {
        (0, _) => "Collecting Logs".to_owned(),
        (1, _) => "Removing Personal Details".to_owned(),
        (_, Some(to)) => format!("Saving to {}", to.label()),
        (_, None) => "Sending the Report".to_owned(),
    };
    c.text_center(
        240.,
        128. + Face::S20.mid_offset(),
        &title,
        Face::S20,
        color::TEXT,
    );
    let (x, y, w, h) = (60., 208., 360., 10.);
    c.rrect(x, y, w, h, h / 2., color::TRACK);
    let Some(l) = live else {
        let seg = 72.;
        let t = ui.spin_phase();
        let swing = 0.5 - 0.5 * (std::f32::consts::TAU * t).cos();
        c.rrect(x + (w - seg) * swing, y, seg, h, h / 2., accent);
        c.text_center(
            240.,
            172. + Face::S20.mid_offset(),
            "Starting…",
            Face::S20,
            color::MUTED,
        );
        return;
    };
    let target = l.percent / 100.;
    let fill = ui.download_fill(target, false);
    let shown = if target - fill < 0.004 { target } else { fill };
    c.text_center(
        240.,
        172. + Face::S36.mid_offset(),
        &format!("{}%", (shown * 100.).floor() as u32),
        Face::S36,
        color::TEXT,
    );
    let lit = (w * fill).round();
    if lit >= h {
        c.rrect(x, y, lit, h, h / 2., accent);
        c.glow(x + lit - h / 2., y + h / 2., 14., 9., alpha(accent, 150));
        c.disc(
            x + lit - h / 2.,
            y + h / 2.,
            h / 2. - 1.,
            mix(accent, color::TEXT, 0.55),
        );
    }
    let detail = match (step, saving, l.bytes_done, l.bytes_total) {
        (0, ..) => "The player's logs, settings and hardware details.".to_owned(),
        (1, ..) => "Excludes Wi-Fi and Bluetooth details, accounts and music names.".to_owned(),
        (_, Some(_), ..) => "Into the Error Reports folder.".to_owned(),
        (_, None, Some(done), Some(total)) => {
            format!("{} of {} KB", done.div_ceil(1000), total.div_ceil(1000))
        }
        (_, None, ..) => "Over Wi-Fi, encrypted.".to_owned(),
    };
    c.text_center(
        240.,
        242. + Face::R13.mid_offset(),
        &detail,
        Face::R13,
        color::MUTED,
    );
    c.text_center(
        240.,
        261. + Face::R13.mid_offset(),
        &l.seconds_left
            .map(time_left)
            .unwrap_or_else(|| "This takes about ten seconds.".to_owned()),
        Face::R13,
        color::DIM,
    );
}

/// The one-step update (Beta 7.1) over every screen: download and check
/// with live progress; the restart to install is `views_system::installing`.
pub(crate) fn update_overlay(c: &mut Canvas, ui: &Ui, m: &AppModel) {
    if ui.update_restarting {
        crate::views_system::installing(c);
        return;
    }
    c.rect(0., 0., WIDTH, HEIGHT, color::BG);
    components::status_bar(c, ui, m, "Software Update", false);
    download_progress(
        c,
        ui,
        m.platform.download.as_ref(),
        ui.accent(),
        crate::update_cancellable(m),
    );
}

/// "23.4" for 23 400 000 bytes.
fn megabytes(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / 1e6)
}

/// "3.2 MB/s", or "640 KB/s" below a megabyte per second.
fn rate(bytes_per_s: u64) -> String {
    if bytes_per_s >= 1_000_000 {
        format!("{:.1} MB/s", bytes_per_s as f64 / 1e6)
    } else {
        format!("{} KB/s", (bytes_per_s / 1000).max(1))
    }
}

/// A calm estimate: seconds in fives, then minutes.
fn time_left(seconds: u64) -> String {
    match seconds {
        0..=9 => "A few seconds left".into(),
        10..=59 => format!("About {} seconds left", (seconds + 2) / 5 * 5),
        60..=89 => "About a minute left".into(),
        _ => format!("About {} minutes left", (seconds + 30) / 60),
    }
}

/// Software Update while there is nothing to choose: a download, or what is being done.
fn update(c: &mut Canvas, ui: &Ui, m: &AppModel, page: &Page) {
    let accent = ui.accent();
    let phase = &m.platform.snapshot.update.phase;
    let (tint, icon) = match phase {
        UpdatePhase::UpToDate => (color::SUCCESS, Icon::Check),
        UpdatePhase::Available { .. } | UpdatePhase::ReadyToInstall | UpdatePhase::Downloading => {
            (0x6EA0FFFF, Icon::Download)
        }
        UpdatePhase::Failed(_) => (color::WARNING, Icon::Warning),
        _ => (color::MUTED, Icon::Info),
    };
    let downloading = *phase == UpdatePhase::Downloading
        || m.platform
            .busy
            .is_some_and(reborn_core::PlatformTask::is_update_stage);
    if downloading {
        download_progress(c, ui, m.platform.download.as_ref(), accent, false);
        return;
    }
    let (title, body) = page
        .hero
        .as_ref()
        .map(|h| (h.title.clone(), h.body.clone()))
        .unwrap_or_else(|| ("Software".into(), String::new()));
    c.rrect(10., 38., WIDTH - 20., 86., 16., alpha(tint, 34));
    c.rrect_outline(10., 38., WIDTH - 20., 86., 16., 1., alpha(tint, 110));
    c.disc(46., 81., 18., tint);
    c.icon(icon, 46., 81., 20., color::INK);
    c.text_mid(76., 62., 360., &title, Face::S17, color::TEXT);
    for (i, line) in text::wrap(Face::R11, &body, 360., 3).iter().enumerate() {
        c.text_mid(
            76.,
            84. + i as f32 * 15.,
            360.,
            line,
            Face::R11,
            color::MUTED,
        );
    }
}

/// The Internal Storage card while the old storage is not set up yet.
pub(crate) fn internal_note(setup: reborn_core::platform::InternalSetup) -> Option<&'static str> {
    use reborn_core::platform::InternalSetup;
    match setup {
        InternalSetup::Waiting { .. } => Some("Not set up · Files preserved"),
        InternalSetup::Pending(wait) => Some(pending_note(wait)),
        InternalSetup::Running => Some("Setting up…"),
        _ => None,
    }
}

/// A low battery keeps the setup waiting at every start until a charger is connected.
pub(crate) fn pending_note(wait: reborn_core::platform::SetupWait) -> &'static str {
    match wait {
        reborn_core::platform::SetupWait::Battery => "Connect a charger and restart",
        reborn_core::platform::SetupWait::Restart => "Restart to finish setting up",
    }
}
