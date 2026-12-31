//! Settings in two halves in every skin. A skin describes lists; this makes the settings pages
//! out of its `list` layout: its background and title bar stay, its highlight is narrowed to the
//! left half, its fonts and colours write the rows, and beside them stands what Reborn's own
//! settings say about the row in focus (`views_places::Details`). So a change to the settings
//! reaches every skin at once, and no skin has to be changed for it.
use super::{
    atlas::Font,
    draw::{icon_at, shape, Row, Scene, Writer},
    Align, Bx, Case, Cond, El, Flag, FontRef, ListSource, Node, Paint, Scroll, Seg, Skin, Var,
    LAYOUTS,
};
use crate::{
    canvas::{Canvas, Icon},
    place_details::{self, Mark},
    text::Face,
    theme::{fade, HEIGHT, WIDTH},
    views_places::{self, Details},
    views_store::skin_picture,
    RowKind,
};
use reborn_core::Screen;

/// The left half's part of the width.
const LEFT: f32 = 0.54;
/// Rows are at least this high (two lines have room) and at most that.
const ROW: (f32, f32) = (44., 48.);
/// The longest name of a place: it has to fit beside its icon.
const LONGEST: &str = "Display & Battery";
/// The room a place's icon takes before its name.
const ICON_ROOM: f32 = 28.;

/// How a text is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ink {
    font: FontRef,
    paint: Paint,
    tracking: f32,
    case: Case,
}

/// A row of the left half: name, how it is set, switch, check or chevron.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Setting {
    pub(super) b: Bx,
    label: Ink,
    detail: Ink,
    /// The name and the value fit under each other.
    two_lines: bool,
}

/// The right half.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Panel {
    pub(super) b: Bx,
    label: Ink,
    detail: Ink,
}

// ------------------------------------------------------------------ the layout

/// The settings layout made from a skin's `list`, if that holds a list of rows.
pub(super) fn derive(list: &[Node], fonts: &[Font]) -> Option<Vec<Node>> {
    let found = find(list, 0., 0.)?;
    let left = found.b.x.max(0.);
    let wide = found.b.w >= 400.;
    let mut around = Around {
        list: found.b,
        text_x: found.b.x + label(found.row)?.0.x,
        wide,
        right: if wide {
            (found.b.x + found.b.w).min(WIDTH)
        } else {
            WIDTH
        },
        bottom: HEIGHT,
    };
    let mut out = around.keep(list, 0., 0.);
    let (top, right) = (found.b.y, around.right);
    let half = ((right - left) * LEFT).round();
    let row_h = found.row_h.clamp(ROW.0, ROW.1);
    let rows = ((around.bottom - 2. - top) / row_h).floor().max(1.);
    let shape = Shape {
        list_w: found.b.w,
        row_h: found.row_h,
        dw: found.b.w - half,
        dh: row_h - found.row_h,
    };
    let row = |template: &[Node], plain: &[Node]| -> Option<Vec<Node>> {
        let (b, mut ink) = label(template).or_else(|| label(plain))?;
        let room = half - b.x - ICON_ROOM - 10.;
        ink.font = fitting(fonts, ink, room);
        let mut small = small(template, plain, fonts, ink);
        // A value that stood beside the highlight is on it now, so it takes the name's colour.
        let beside = written(template, Var::Detail, 0.)
            .is_some_and(|(b, _)| b.x >= edge(template, found.b.w));
        if beside {
            small.paint = ink.paint;
        }
        let mut nodes = shape.narrowed(template, b.x);
        let writer = |ink: Ink| writer(fonts, ink);
        nodes.push(node(El::Setting(Box::new(Setting {
            b: Bx {
                x: b.x,
                y: 0.,
                w: edge(&nodes, half) - b.x - 12.,
                h: row_h,
            },
            label: ink,
            detail: small,
            two_lines: (writer(ink).px() + writer(small).px()) * 1.3 <= row_h
                && !crossed(&nodes, row_h),
        }))));
        Some(nodes)
    };
    let plain = row(found.row, found.row)?;
    let (_, mut ink) = label(found.row)?;
    ink.font = fitting(fonts, ink, right - left - half - 24.);
    let detail = small(found.row, found.row, fonts, ink);
    out.push(node(El::List {
        b: Bx {
            x: left,
            y: top,
            w: half,
            h: rows * row_h,
        },
        rows: rows as usize,
        row_h,
        source: ListSource::Rows,
        focused: row(found.focused, found.row)?,
        row: plain,
        scroll: found.scroll.map(|s| Scroll {
            x: half + 3.,
            w: s.w.min(3.),
            ..s.clone()
        }),
    }));
    out.push(node(El::Details(Box::new(Panel {
        b: Bx {
            x: left + half + 18.,
            y: top + 4.,
            w: right - left - half - 30.,
            h: around.bottom - top - 12.,
        },
        label: ink,
        detail,
    }))));
    Some(out)
}

/// The right edge of a row's highlight.
fn edge(row: &[Node], half: f32) -> f32 {
    row.iter()
        .filter_map(|n| match &n.el {
            El::Rect { b, .. } | El::Picture { b, .. } if b.w > half * 0.5 && b.h > 20. => {
                Some(b.x + b.w)
            }
            El::Group { dx, children, .. } => Some(dx + edge(children, half - dx)),
            _ => None,
        })
        .fold(half, f32::min)
}

/// A line runs through the middle of the row, where two lines of text would meet.
fn crossed(row: &[Node], row_h: f32) -> bool {
    row.iter().any(|n| match &n.el {
        El::Rect { b, .. } | El::Picture { b, .. } => {
            b.w > 100. && b.h <= 4. && (0.35..0.65).contains(&(b.y / row_h))
        }
        El::Group { children, .. } => crossed(children, row_h),
        _ => false,
    })
}

fn node(el: El) -> Node {
    Node {
        when: None,
        el,
        turn: None,
    }
}

/// What a condition is on a page of settings, where that is known beforehand.
fn known(flag: Flag) -> Option<bool> {
    match flag {
        Flag::Back => Some(true),
        // The page's line stands in the panel, so what a skin keeps for it is free.
        Flag::HasStatus
        | Flag::Empty
        | Flag::HasFacts
        | Flag::HasBody
        | Flag::HasAction
        | Flag::RowArt
        | Flag::Numbered
        | Flag::Current
        | Flag::PlayAll
        | Flag::ShuffleAll => Some(false),
        Flag::Screen(i) => match LAYOUTS.get(usize::from(i)) {
            Some(&"list") => Some(true),
            Some(&("settings" | "sound" | "playback" | "crossfade" | "balance" | "output"))
            | Some(&("screen_off" | "headphone_level" | "dac_filter" | "display" | "customize"))
            | Some(
                &("library" | "date_time" | "maintenance" | "updates" | "service" | "battery"),
            )
            | Some(&("bluetooth" | "wifi" | "error_reports" | "home_menu" | "equalizer"))
            | Some(&"time_zone") => None,
            _ => Some(false),
        },
        _ => None,
    }
}

/// Whether a condition can be true on a page of settings.
fn possible(when: Option<&Cond>) -> bool {
    when.is_none_or(|alts| alts.iter().any(|all| all.iter().all(holds)))
}

fn holds((not, flag): &(bool, Flag)) -> bool {
    known(*flag) != Some(*not)
}

/// What is left of a condition to ask when it is drawn.
fn settled(when: Option<&Cond>) -> Option<Cond> {
    let mut left = vec![];
    for all in when?.iter().filter(|all| all.iter().all(holds)) {
        let ask: Vec<_> = all
            .iter()
            .filter(|(_, f)| known(*f).is_none())
            .copied()
            .collect();
        if ask.is_empty() {
            return None;
        }
        left.push(ask);
    }
    Some(left)
}

/// Shown only for a switch, a check, a chevron or a value, which a `Setting` draws itself.
fn replaced(when: Option<&Cond>) -> bool {
    let own = |(not, flag): &(bool, Flag)| {
        let own = matches!(
            flag,
            Flag::Toggle | Flag::On | Flag::Check | Flag::Checked | Flag::Chevron | Flag::HasDetail
        );
        own && !not
    };
    when.is_some_and(|alts| alts.iter().all(|all| all.iter().any(own)))
}

struct Found<'a> {
    pub(super) b: Bx,
    row_h: f32,
    row: &'a [Node],
    focused: &'a [Node],
    scroll: Option<&'a Scroll>,
}

/// The list shown on a page of settings, and where it stands.
fn find(nodes: &[Node], ox: f32, oy: f32) -> Option<Found<'_>> {
    nodes
        .iter()
        .filter(|n| possible(n.when.as_ref()))
        .find_map(|n| match &n.el {
            El::List {
                b,
                rows,
                row_h,
                source: ListSource::Rows,
                row,
                focused,
                scroll,
            } => Some(Found {
                b: Bx {
                    x: b.x + ox,
                    y: b.y + oy,
                    w: b.w,
                    h: *rows as f32 * row_h,
                },
                row_h: *row_h,
                row,
                focused,
                scroll: scroll.as_ref(),
            }),
            El::Group { dx, dy, children } => find(children, ox + dx, oy + dy),
            _ => None,
        })
}

/// What a skin draws around its list, and the room that leaves.
struct Around {
    list: Bx,
    text_x: f32,
    /// The list takes the page's width; otherwise what stands beside it makes room.
    wide: bool,
    right: f32,
    bottom: f32,
}

impl Around {
    fn keep(&mut self, nodes: &[Node], ox: f32, oy: f32) -> Vec<Node> {
        let mut out = vec![];
        for n in nodes.iter().filter(|n| possible(n.when.as_ref())) {
            if let El::Group { dx, dy, children } = &n.el {
                let children = self.keep(children, ox + dx, oy + dy);
                if !children.is_empty() {
                    let mut group = n.clone();
                    group.when = settled(n.when.as_ref());
                    group.el = El::Group {
                        dx: *dx,
                        dy: *dy,
                        children,
                    };
                    out.push(group);
                }
            } else if self.stays(n, ox, oy) {
                let mut n = n.clone();
                n.when = settled(n.when.as_ref());
                out.push(n);
            }
        }
        out
    }

    fn stays(&mut self, n: &Node, ox: f32, oy: f32) -> bool {
        if matches!(&n.el, El::Text { text, .. } if text.contains(&Seg::Var(Var::Status))) {
            return false;
        }
        let Some(b) = bounds(n, ox, oy) else {
            return false;
        };
        let (l, right, bottom) = (self.list, b.x + b.w, b.y + b.h);
        let (l_right, l_bottom) = (l.x + l.w, l.y + l.h);
        let behind = b.x <= l.x + 12. && right >= l_right.min(WIDTH) - 12.;
        if behind && b.y <= l.y + 12. && bottom >= l_bottom.min(HEIGHT) - 12. {
            // A pane the list lies in: both halves stay inside.
            if !matches!(n.el, El::Art { .. }) {
                if right < WIDTH - 1. {
                    self.right = self.right.min(right);
                }
                if bottom < HEIGHT - 1. {
                    self.bottom = self.bottom.min(bottom);
                }
                return true;
            }
            return false;
        }
        if bottom <= l.y + 3. {
            return true;
        }
        if b.y >= l_bottom - 3. {
            // A footer; one beside a narrow list belongs to what stood there.
            if !self.wide && b.x >= l_right {
                return false;
            }
            self.bottom = self.bottom.min(b.y);
            return true;
        }
        right <= self.text_x || (self.wide && b.x >= l_right)
    }
}

/// Where an element stands, turned as it is drawn.
fn bounds(n: &Node, ox: f32, oy: f32) -> Option<Bx> {
    let square = |x: f32, y: f32, side: f32| Bx {
        x,
        y,
        w: side,
        h: side,
    };
    let b = match &n.el {
        El::Rect { b, .. }
        | El::Gradient { b, .. }
        | El::Picture { b, .. }
        | El::Text { b, .. }
        | El::Bar { b, .. } => *b,
        El::Art { b, .. } => square(b.x, b.y, b.w),
        El::Icon { x, y, size, .. } => square(*x, *y, *size),
        El::Indicators { x, y, look } => Bx {
            x: x - 4. * look.size,
            y: *y,
            w: 4. * look.size,
            h: look.size,
        },
        // Reborn's own battery and icons in the status bar; its drawing of the page is not one.
        El::Native { part, .. } if *part == super::NativePart::Status => Bx {
            x: 300.,
            y: 0.,
            w: 180.,
            h: 34.,
        },
        _ => return None,
    };
    let b = match n.turn {
        None => b,
        Some(t) => {
            let (sin, cos) = t.angle.sin_cos();
            let turned = [
                (b.x, b.y),
                (b.x + b.w, b.y),
                (b.x, b.y + b.h),
                (b.x + b.w, b.y + b.h),
            ]
            .map(|(x, y)| {
                let (x, y) = (x - t.x, y - t.y);
                (t.x + x * cos - y * sin, t.y + x * sin + y * cos)
            });
            let low = |v: [f32; 4]| v.into_iter().fold(f32::MAX, f32::min);
            let high = |v: [f32; 4]| v.into_iter().fold(f32::MIN, f32::max);
            let (xs, ys) = (turned.map(|p| p.0), turned.map(|p| p.1));
            Bx {
                x: low(xs),
                y: low(ys),
                w: high(xs) - low(xs),
                h: high(ys) - low(ys),
            }
        }
    };
    Some(Bx {
        x: b.x + ox,
        y: b.y + oy,
        ..b
    })
}

/// A row's highlight and lines, made for a row of the page's width, in the left half.
struct Shape {
    list_w: f32,
    row_h: f32,
    dw: f32,
    dh: f32,
}

impl Shape {
    fn narrowed(&self, nodes: &[Node], text_x: f32) -> Vec<Node> {
        let mut out = vec![];
        let kept = |n: &&Node| possible(n.when.as_ref()) && !replaced(n.when.as_ref());
        for n in nodes.iter().filter(kept) {
            let mut n = n.clone();
            n.when = settled(n.when.as_ref());
            let stays = match &mut n.el {
                El::Group { children, .. } => {
                    *children = self.narrowed(children, text_x);
                    !children.is_empty()
                }
                El::Rect { b, .. } | El::Gradient { b, .. } | El::Picture { b, .. } => {
                    *b = self.fit(*b);
                    b.w > 0. && b.h > 0.
                }
                // A number or a sign before the name.
                El::Text { b, text, .. } => {
                    let named = |v: &Seg| matches!(v, Seg::Var(Var::Label | Var::Detail));
                    b.h += self.dh;
                    b.x + b.w <= text_x + 2. && !text.iter().any(named)
                }
                _ => false,
            };
            if stays {
                out.push(n);
            }
        }
        out
    }

    fn fit(&self, mut b: Bx) -> Bx {
        if b.w > self.list_w * 0.5 {
            // One that made room for a column at the right has no need to now.
            let gap = (self.list_w - b.x - b.w).min(14.);
            b.w = self.list_w - self.dw - gap - b.x;
        } else if b.x > self.list_w * 0.5 {
            b.x -= self.dw;
        }
        let middle = (b.y + b.h / 2.) / self.row_h;
        if b.h > self.row_h * 0.5 {
            b.h += self.dh;
        } else if (0.4..0.6).contains(&middle) {
            b.y += self.dh / 2.;
        } else if b.y > self.row_h * 0.5 {
            b.y += self.dh;
        } else if b.h > self.row_h * 0.3 {
            b.y += self.dh / 2.;
        }
        b
    }
}

/// The text of a row that `var` stands in, where it can be shown, and how it is written: the last
/// one, which lies over its shadow.
fn written(nodes: &[Node], var: Var, ox: f32) -> Option<(Bx, Ink)> {
    nodes
        .iter()
        .rev()
        .filter(|n| possible(n.when.as_ref()) && !greyed(n.when.as_ref()))
        .find_map(|n| match &n.el {
            El::Text {
                b,
                text,
                font,
                paint,
                tracking,
                case,
                ..
            } if text.contains(&Seg::Var(var)) => Some((
                Bx { x: b.x + ox, ..*b },
                Ink {
                    font: *font,
                    paint: *paint,
                    tracking: *tracking,
                    case: *case,
                },
            )),
            El::Group { dx, children, .. } => written(children, var, ox + dx),
            _ => None,
        })
}

/// Shown for a row that can't be chosen.
fn greyed(when: Option<&Cond>) -> bool {
    when.is_some_and(|alts| {
        alts.iter()
            .all(|all| all.contains(&(false, Flag::Disabled)))
    })
}

fn label(row: &[Node]) -> Option<(Bx, Ink)> {
    written(row, Var::Label, 0.)
}

fn writer(fonts: &[Font], ink: Ink) -> Writer<'_> {
    Writer {
        font: ink.font,
        fonts,
        tracking: ink.tracking,
    }
}

/// The skin's fonts with every Latin letter (a display font may hold only ASCII), largest first.
fn whole(fonts: &[Font]) -> Vec<(usize, f32)> {
    let mut found: Vec<_> = fonts
        .iter()
        .enumerate()
        .filter(|(_, f)| f.glyphs.contains_key(&'é'))
        .map(|(i, f)| (i, f.px))
        .collect();
    found.sort_by(|a, b| b.1.total_cmp(&a.1));
    found
}

/// The row's own font, or the skin's next smaller one in which the longest name fits.
fn fitting(fonts: &[Font], ink: Ink, room: f32) -> FontRef {
    let fits = |font: FontRef| {
        let ink = Ink { font, ..ink };
        writer(fonts, ink).width(&cased(LONGEST, ink.case)) <= room
    };
    if fits(ink.font) {
        return ink.font;
    }
    let px = writer(fonts, ink).px();
    whole(fonts)
        .into_iter()
        .filter(|(_, size)| *size < px)
        .map(|(i, _)| FontRef::Skin(i))
        .find(|font| fits(*font))
        .unwrap_or(FontRef::Builtin(Face::R15))
}

/// The values and explanations: the skin's font for them, or its nearest one of a size that
/// leaves room for a few lines.
fn small(row: &[Node], plain: &[Node], fonts: &[Font], label: Ink) -> Ink {
    let detail = written(row, Var::Detail, 0.).or_else(|| written(plain, Var::Detail, 0.));
    let ink = detail.map_or(label, |(_, ink)| Ink {
        case: label.case,
        ..ink
    });
    let good = 11f32..=16.5;
    let px = writer(fonts, ink).px();
    if (11. ..=18.).contains(&px) {
        return ink;
    }
    let near = whole(fonts)
        .into_iter()
        .filter(|(_, size)| good.contains(size))
        .min_by(|a, b| (a.1 - 14.).abs().total_cmp(&(b.1 - 14.).abs()));
    Ink {
        font: near.map_or(FontRef::Builtin(Face::R13), |(i, _)| FontRef::Skin(i)),
        tracking: 0.,
        ..ink
    }
}

fn cased(s: &str, case: Case) -> String {
    match case {
        Case::Normal => s.to_owned(),
        Case::Upper => s.to_uppercase(),
        Case::Lower => s.to_lowercase(),
    }
}

// ------------------------------------------------------------------ drawing

/// One line written in `ink`, its middle at `mid`.
fn line(c: &mut Canvas, s: &Scene, ink: Ink, text: &str, (x, mid, w): (f32, f32, f32), to: Align) {
    let writer = writer(&s.skin.fonts, ink);
    let text = writer.fit(&cased(text, ink.case), w);
    let x = match to {
        Align::Right => x + w - writer.width(&text),
        _ => x,
    };
    let color = s.paint(ink.paint);
    writer.draw(c, x.round(), mid + writer.mid(), &text, color);
}

/// Lines from `top` down; returns where the next one would start.
fn lines(c: &mut Canvas, s: &Scene, ink: Ink, text: &str, b: Bx, most: usize) -> f32 {
    let writer = writer(&s.skin.fonts, ink);
    let pitch = pitch(&writer);
    let mut at = b.y;
    for l in writer.wrap(&cased(text, ink.case), b.w, most) {
        let mid = at + pitch / 2. + writer.mid();
        writer.draw(c, b.x.round(), mid, &l, s.paint(ink.paint));
        at += pitch;
    }
    at
}

fn pitch(writer: &Writer) -> f32 {
    (writer.px() * 1.3).round()
}

/// A row of the left half, at its list's place.
pub(super) fn setting(c: &mut Canvas, s: &Scene, d: &Setting, (ox, oy): (f32, f32), row: &Row) {
    let item = row.item;
    let mut label = d.label;
    if !item.enabled {
        label.paint = d.detail.paint;
    }
    let ink = s.paint(label.paint);
    let (mut x, mid, right) = (d.b.x + ox, oy + d.b.h / 2., d.b.x + ox + d.b.w);
    // The places of the first page: their icons and names; how they are set stands in the panel.
    let places = s.m.screen == Screen::Settings;
    if places {
        let (_, icon) = views_places::place_icon(&item.key);
        // Reborn's icon: a skin's picture may not show on its highlight.
        c.icon(icon, x + 9., mid, 18., ink);
        x += ICON_ROOM;
    }
    let mark = place_details::mark(s.ui, s.m, item);
    if let Some(mark) = mark {
        sign(c, s, mark, (right, mid), label.paint);
    }
    // One line has no room for "Connected": a check beside the network's signal says it.
    let signal = matches!(mark, Some(Mark::Signal(_)));
    let joined = signal && !d.two_lines && place_details::connected(s.m, item);
    if joined {
        icon_at(c, s, Icon::Check, right - 34., mid, 16., label.paint);
    }
    let end = match item.kind {
        _ if joined => right - 48.,
        _ if mark.is_some() => right - 30.,
        RowKind::Toggle(on) => {
            switch(c, right, mid, on, ink);
            right - 42.
        }
        RowKind::Check(true) => {
            icon_at(c, s, Icon::Check, right - 8., mid, 16., label.paint);
            right - 22.
        }
        RowKind::Chevron if !places => {
            icon_at(c, s, Icon::Chevron, right - 6., mid, 14., label.paint);
            right - 18.
        }
        _ => right,
    };
    let room = end - x;
    let value = if places { "" } else { &item.secondary };
    let writer = writer(&s.skin.fonts, label);
    let small = self::writer(&s.skin.fonts, d.detail);
    if !value.is_empty() && d.two_lines {
        let up = (small.px() * 0.6).round();
        let down = (writer.px() * 0.58).round();
        line(c, s, label, &item.label, (x, mid - up, room), Align::Left);
        line(c, s, d.detail, value, (x, mid + down, room), Align::Left);
    } else if writer.width(&cased(&item.label, label.case)) > room && small.px() < writer.px() {
        // A long name in two small lines rather than cut.
        let ink = Ink {
            paint: label.paint,
            ..d.detail
        };
        let count = small.wrap(&cased(&item.label, ink.case), room, 2).len();
        let y = mid - pitch(&small) * count as f32 / 2.;
        lines(
            c,
            s,
            ink,
            &item.label,
            Bx {
                x,
                y,
                w: room,
                h: 0.,
            },
            2,
        );
    } else {
        line(c, s, label, &item.label, (x, mid, room), Align::Left);
    }
}

/// How a network or a device stands, at the end of its row.
fn sign(c: &mut Canvas, s: &Scene, mark: Mark, (right, mid): (f32, f32), paint: Paint) {
    let ink = s.paint(paint);
    match mark {
        Mark::Signal(bars) => {
            for i in 0..4u8 {
                let h = 4. + f32::from(i) * 3.;
                let x = right - 22. + f32::from(i) * 6.;
                let ink = if i < bars { ink } else { fade(ink, 0.3) };
                c.rect(x.round(), (mid + 7. - h).round(), 4., h, ink);
            }
        }
        Mark::Busy => {
            let phase = s.ui.spin_phase();
            c.spinner(right - 9., mid, 7., ink, fade(ink, 0.3), phase);
        }
        Mark::Tick => icon_at(c, s, Icon::Check, right - 8., mid, 16., paint),
    }
}

/// A switch in one colour, so that it can be read on any highlight.
fn switch(c: &mut Canvas, right: f32, mid: f32, on: bool, ink: u32) {
    let (w, h) = (34., 18.);
    let x = right - w;
    c.rrect_outline(x, mid - h / 2., w, h, h / 2., 2., ink);
    if on {
        c.disc(x + w - h / 2., mid, 5.5, ink);
    } else {
        c.ring(x + h / 2., mid, 5.5, 2., ink);
    }
}

/// What there is to know about the row in focus.
pub(super) fn panel(c: &mut Canvas, s: &Scene, p: &Panel) {
    let Some(page) = s.page else {
        return;
    };
    let focus = s.m.navigation.focus.min(page.rows.len().saturating_sub(1));
    let Some(row) = page.rows.get(focus) else {
        return;
    };
    let d = views_places::details(s.ui, s.m, s.tracks, page, row);
    let b = p.b;
    let rule = Bx {
        x: b.x - 10.,
        w: 1.,
        ..b
    };
    shape(c, rule, 0., 0., fade(s.paint(p.detail.paint), 0.4));
    let mut at = lines(c, s, p.label, &d.title, b, 2) + 4.;
    if let Some(skin) = &d.picture {
        let h = (b.w * 0.75).min(b.h * 0.5);
        skin_picture(c, s.ui, skin, [b.x, at, h / 0.75, h]);
        at += h + 6.;
    }
    let small = writer(&s.skin.fonts, p.detail);
    let step = pitch(&small);
    // Without words of its own the panel has room for a long one ("Searching…").
    let most = if d.words.is_empty() { 6 } else { 4 };
    let foot = small.wrap(&cased(&d.foot, p.detail.case), b.w, most).len();
    let bottom = b.y + b.h - foot as f32 * step;
    if !d.foot.is_empty() {
        lines(c, s, p.detail, &d.foot, Bx { y: bottom, ..b }, most);
    }
    let strong = Ink {
        paint: p.label.paint,
        ..p.detail
    };
    if !d.value.is_empty() {
        at = lines(c, s, strong, &d.value, Bx { y: at, ..b }, 2) + 4.;
    }
    at = slider(c, s, p, &d, at);
    if let Some(gains) = &d.curve {
        let (ink, soft) = (s.paint(p.label.paint), fade(s.paint(p.detail.paint), 0.35));
        let h = (b.h * 0.3).round();
        views_places::curve(c, gains, [b.x, at + 4., b.w, h], [ink, soft, ink]);
        at += h + 12.;
    }
    if d.words.is_empty() {
        facts(c, s, p, &d.facts, (at, bottom - 6.));
        return;
    }
    let room = ((bottom - 6. - at) / step).max(1.) as usize;
    let fits = |w: &&String| small.wrap(&cased(w, p.detail.case), b.w, room + 1).len() <= room;
    if let Some(words) = d.words.iter().find(fits).or(d.words.last()) {
        lines(c, s, p.detail, words, Bx { y: at, ..b }, room);
    }
}

/// The slider of a setting that has one; its knob is larger while the wheel moves it.
fn slider(c: &mut Canvas, s: &Scene, p: &Panel, d: &Details, at: f32) -> f32 {
    let Some((level, adjusting)) = d.level else {
        return at;
    };
    let (ink, track) = (s.paint(p.label.paint), fade(s.paint(p.detail.paint), 0.4));
    let (x, w, mid) = (p.b.x + 7., p.b.w - 14., at + 9.);
    c.rect(x, mid - 2., w, 4., track);
    c.rect(x, mid - 2., (w * level.clamp(0., 1.)).round(), 4., ink);
    let radius = if adjusting { 8. } else { 6. };
    c.disc(x + w * level.clamp(0., 1.), mid, radius, ink);
    at + 24.
}

/// What stands inside a place, and how it is set, as far as there is room.
fn facts(c: &mut Canvas, s: &Scene, p: &Panel, facts: &[(String, String)], (top, end): (f32, f32)) {
    let small = writer(&s.skin.fonts, p.detail);
    let step = pitch(&small) + 5.;
    let strong = Ink {
        paint: p.label.paint,
        ..p.detail
    };
    let b = p.b;
    let room = ((end - top) / step).max(0.) as usize;
    for (i, (name, value)) in facts.iter().take(room).enumerate() {
        let mid = top + (i as f32 + 0.5) * step;
        line(c, s, p.detail, name, (b.x, mid, b.w), Align::Left);
        // Whole or not at all: the page itself has the room for a long one.
        let used = small.width(&cased(name, p.detail.case)) + 8.;
        if used + small.width(&cased(value, p.detail.case)) <= b.w {
            line(c, s, strong, value, (b.x, mid, b.w), Align::Right);
        }
    }
}

impl Skin {
    /// The settings pages made from the skin's list.
    pub(crate) fn settings(&self) -> Option<&[Node]> {
        self.settings.as_deref()
    }
}
