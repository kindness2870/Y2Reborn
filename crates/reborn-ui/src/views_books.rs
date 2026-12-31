//! Audiobooks: the list of books, a book's page with its chapters, and what
//! Now Playing shows while a book plays (chapter, book, author, time left).
use crate::{
    canvas::Canvas,
    components::{self, cover_rounded},
    text::{self, Face},
    theme::{color, WIDTH},
    views_library::pill_row,
    Item, Ui,
};
use reborn_core::{
    books::{self, Book, Listening},
    AppModel, Track,
};
use std::{borrow::Cow, cell::Ref, ops::Deref};

/// The books of a library, with the library they were made from (its
/// address and length).
pub(crate) type BookCache = ((usize, usize), Vec<Book>);

/// The chapters of the book page open now, with the library, the book and the number of files whose
/// chapters are known they were made from.
pub(crate) type PageCache = ((usize, usize), String, usize, Listening);

/// A book page's chapters where they are kept: the playing book's own, or the page's.
enum PageChapters<'a> {
    Playing(&'a Listening),
    Kept(Ref<'a, Listening>),
}
impl Deref for PageChapters<'_> {
    type Target = Listening;
    fn deref(&self) -> &Listening {
        match self {
            Self::Playing(l) => l,
            Self::Kept(l) => l,
        }
    }
}

/// A length for people: "9 h 41 min", "41 min", "40 s".
pub fn length(ms: u64) -> String {
    let minutes = ms / 60_000;
    match minutes {
        0 => format!("{} s", ms / 1000),
        1..60 => format!("{minutes} min"),
        _ => match minutes % 60 {
            0 => format!("{} h", minutes / 60),
            rest => format!("{} h {rest} min", minutes / 60),
        },
    }
}

impl Ui {
    /// Every book in the library (cached until the library changes).
    pub(crate) fn books(&self, tracks: &[Track]) -> Vec<Book> {
        self.with_books(tracks, <[Book]>::to_vec)
    }
    pub fn book(&self, tracks: &[Track], key: &str) -> Option<Book> {
        self.with_books(tracks, |books| books.iter().find(|b| b.key == key).cloned())
    }
    pub(crate) fn with_books<R>(&self, tracks: &[Track], read: impl FnOnce(&[Book]) -> R) -> R {
        let stamp = crate::library_stamp(tracks);
        let mut cache = self.books.borrow_mut();
        let books = match cache.take() {
            Some((seen, books)) if seen == stamp => books,
            _ => books::books(tracks),
        };
        let result = read(&books);
        *cache = Some((stamp, books));
        result
    }

    /// The chapters of `book`'s page, put together once: a book of 1 600 files asked for all of them
    /// several times on each wheel step (Y2Linux #192).
    fn page_chapters<'a>(
        &'a self,
        m: &'a AppModel,
        tracks: &[Track],
        book: &Book,
    ) -> PageChapters<'a> {
        if let Some(playing) = m.book.as_ref().filter(|l| l.key == book.key) {
            return PageChapters::Playing(playing);
        }
        // The marks known, and whether the listener hides this book's.
        let hidden = usize::from(m.library.shelf.whole.contains(&book.key));
        let known = m.library.chapters.len() * 2 + hidden;
        let library = crate::library_stamp(tracks);
        let kept = matches!(&*self.book_page.borrow(), (l, key, n, _)
            if *l == library && *key == book.key && *n == known);
        if !kept {
            let made = listening(m, tracks, book).into_owned();
            *self.book_page.borrow_mut() = (library, book.key.clone(), known, made);
        }
        PageChapters::Kept(Ref::map(self.book_page.borrow(), |page| &page.3))
    }
}

#[cfg(test)]
thread_local! {
    /// How often a book's chapters were put together.
    pub(crate) static LISTENINGS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A book with its chapters as far as they are known (the playing book's
/// own, else from the marks read so far, else one per file). The playing
/// book's are read where they are: its row and page ask on every frame.
pub(crate) fn listening<'a>(m: &'a AppModel, tracks: &[Track], book: &Book) -> Cow<'a, Listening> {
    #[cfg(test)]
    LISTENINGS.with(|n| n.set(n.get() + 1));
    if let Some(playing) = m.book.as_ref().filter(|l| l.key == book.key) {
        return Cow::Borrowed(playing);
    }
    let parts: Vec<&Track> = book.parts.iter().map(|&i| &tracks[i]).collect();
    let whole = m.library.shelf.whole.contains(&book.key);
    let marks: Vec<_> = parts
        .iter()
        .map(|t| m.library.chapters.get(&t.path).filter(|_| !whole))
        .map(|marks| marks.cloned().unwrap_or_default())
        .collect();
    let mut l = Listening::new(book, tracks, 1.0);
    l.chapters = books::spans(&parts, &marks);
    Cow::Owned(l)
}

/// Where the listener is in `book`: (part index, position), live for the
/// playing book, else from the shelf; `None` for a new or finished book.
fn place(m: &AppModel, tracks: &[Track], book: &Book) -> Option<(usize, u64)> {
    if let Some((l, part)) = m.book_part().filter(|(l, _)| l.key == book.key) {
        return (!l.parts.is_empty()).then_some((part, m.position_ms));
    }
    let (_, p) = m.library.shelf.find(book, tracks)?;
    if p.finished {
        return None;
    }
    let part = book.parts.iter().position(|&i| {
        tracks[i].path == p.part_path
            || (tracks[i].filename == p.part_name && tracks[i].size == p.part_size)
    })?;
    Some((part, p.position_ms))
}

fn finished(m: &AppModel, tracks: &[Track], book: &Book) -> bool {
    m.library
        .shelf
        .find(book, tracks)
        .is_some_and(|(_, p)| p.finished)
}

/// "Chapter 3 of 12 · 45 %", "Finished", or the author and the length.
pub(crate) fn status(m: &AppModel, tracks: &[Track], book: &Book) -> String {
    if finished(m, tracks, book) {
        return FINISHED.into();
    }
    let at = place(m, tracks, book);
    if at.is_none() && book.duration_ms > 0 {
        // A new book's line needs no chapters: most of a shelf, made again on each return to it.
        return about(book, length(book.duration_ms));
    }
    place_line(book, &listening(m, tracks, book), at)
}

/// A new book's author and size.
fn about(book: &Book, size: String) -> String {
    [book.author.clone(), size]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// How far the listener is in `book`, in thousandths; none for a new or finished one.
pub(crate) fn done(m: &AppModel, tracks: &[Track], book: &Book) -> Option<u16> {
    let (part, position) = place(m, tracks, book)?;
    let (done, total) = listening(m, tracks, book).progress(part, position)?;
    Some(crate::shelves::per_mille(done, total))
}

/// "58 h 20 min left" of a book in progress whose length is known.
pub(crate) fn left(m: &AppModel, tracks: &[Track], book: &Book) -> Option<String> {
    let (part, position) = place(m, tracks, book)?;
    let (done, total) = listening(m, tracks, book)
        .progress(part, position)
        .filter(|(done, total)| total > done)?;
    Some(format!("{} left", length(total - done)))
}

/// What `status` says of a book not finished: where the listener is in its
/// chapters `l`, else its author and length.
fn place_line(book: &Book, l: &Listening, at: Option<(usize, u64)>) -> String {
    match at {
        // One piece (an episode, a book without chapters): what is left says more.
        Some((part, position)) if l.chapters.len() <= 1 => l
            .progress(part, position)
            .filter(|(done, total)| total > done)
            .map_or_else(String::new, |(done, total)| {
                format!("{} left", length(total - done))
            }),
        Some((part, position)) => {
            let chapter = l.chapter_at(part, position).map_or(1, |c| c + 1);
            let mut s = format!("Chapter {chapter} of {}", l.chapters.len());
            if let Some((done, total)) = l.progress(part, position).filter(|(_, t)| *t > 0) {
                s += &format!(" · {} %", done * 100 / total);
            }
            s
        }
        None if book.duration_ms > 0 => about(book, length(book.duration_ms)),
        None => about(
            book,
            components::count(l.chapters.len(), "chapter", "chapters"),
        ),
    }
}

/// What a finished book's line says.
const FINISHED: &str = "Finished";

/// The prefix of a series' row key and of its page's filter.
pub(crate) const SERIES: &str = "series:";

/// A series' row key and its page's filter: the key, then its name for the
/// page's title.
pub(crate) fn series_filter(s: &books::Series) -> String {
    format!("{SERIES}{}\u{1f}{}", s.key, s.name)
}

/// The series a filter opens: (key, name).
pub(crate) fn parse_series(filter: &str) -> Option<(&str, &str)> {
    filter.strip_prefix(SERIES)?.split_once('\u{1f}')
}

/// Where a book stands: 0 in progress (with when it was last heard), 1 new,
/// 2 finished.
pub(crate) fn standing(m: &AppModel, tracks: &[Track], b: &Book) -> (u8, i64) {
    let saved = m.library.shelf.find(b, tracks).map(|(_, p)| p.clone());
    let playing = m.book.as_ref().is_some_and(|l| l.key == b.key);
    match saved {
        _ if playing => (0, i64::MAX),
        Some(p) if p.finished => (2, 0),
        Some(p) => (0, p.updated),
        None => (1, 0),
    }
}

pub(crate) fn book_item(m: &AppModel, tracks: &[Track], b: &Book) -> Item {
    let mut item =
        Item::new(b.title.clone(), format!("book:{}", b.key)).with_secondary(status(m, tracks, b));
    item.art = b.art;
    item.progress = done(m, tracks, b);
    item
}

/// Audiobooks: books in progress first (the last listened first), then the
/// new ones A to Z, finished books last. A series (Y2Linux #144) is one row,
/// standing where its most recently heard (else its first new) book would;
/// its page lists its books in series order.
pub(crate) fn book_rows(m: &AppModel, tracks: &[Track], all: &[Book]) -> Vec<Item> {
    let grouped = m.settings.audiobook_series;
    let mut rows: Vec<((u8, i64, String), Item)> = vec![];
    let mut series: std::collections::HashMap<&str, usize> = Default::default();
    for b in all {
        let (group, recent) = standing(m, tracks, b);
        let order = (group, -recent, String::new());
        match b.series.as_ref().filter(|_| grouped) {
            Some(s) => match series.get(s.key.as_str()) {
                Some(&at) => rows[at].0 = rows[at].0.clone().min(order),
                None => {
                    series.insert(&s.key, rows.len());
                    rows.push((order, Item::new(s.name.clone(), series_filter(s))));
                }
            },
            None => rows.push((order, book_item(m, tracks, b))),
        }
    }
    for (key, &at) in &series {
        describe_series(&mut rows[at].1, tracks, all, key);
    }
    // A new series stands among the new books A to Z by its name.
    for (order, item) in &mut rows {
        if order.0 == 1 {
            order.2 = reborn_core::sort::fold(&item.label);
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows.into_iter().map(|(_, item)| item).collect()
}

/// A series' cover, how many books it has and their author when they share one.
fn describe_series(item: &mut Item, tracks: &[Track], all: &[Book], key: &str) {
    let members = books::series_books(all, key);
    item.art = members
        .iter()
        .fold(None, |art, b| books::better_cover(tracks, art, b.art));
    let author = members
        .iter()
        .map(|b| b.author.as_str())
        .try_fold(None, |seen: Option<&str>, a| match seen {
            Some(s) if s != a => Err(()),
            _ => Ok(Some(a)),
        })
        .ok()
        .flatten()
        .filter(|a| !a.is_empty());
    item.secondary = [
        Some(components::count(members.len(), "book", "books")),
        author.map(str::to_owned),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ");
}

/// Every series A to Z.
pub(crate) fn series_rows(tracks: &[Track], all: &[Book]) -> Vec<Item> {
    let mut series: std::collections::BTreeMap<&str, &books::Series> = Default::default();
    for s in all.iter().filter_map(|b| b.series.as_ref()) {
        series.entry(&s.key).or_insert(s);
    }
    let mut rows: Vec<Item> = series
        .into_iter()
        .map(|(key, s)| {
            let mut item = Item::new(s.name.clone(), series_filter(s));
            describe_series(&mut item, tracks, all, key);
            item
        })
        .collect();
    rows.sort_by_cached_key(|r| crate::catalog::name_key(&r.label));
    rows
}

/// A book's page: Continue (or Play) and Start Over, then its chapters.
pub(crate) fn page_rows(ui: &Ui, m: &AppModel, tracks: &[Track]) -> Vec<Item> {
    page_window(ui, m, tracks, 0, usize::MAX)
}

/// How many rows the page has.
pub(crate) fn page_len(ui: &Ui, m: &AppModel, tracks: &[Track]) -> usize {
    ui.book(tracks, &m.navigation.filter).map_or(0, |book| {
        let l = ui.page_chapters(m, tracks, &book);
        page_buttons(m, tracks, &book, &l).len() + l.chapters.len()
    })
}

/// Up to `count` of the page's rows from row `offset`: only these are made.
pub(crate) fn page_window(
    ui: &Ui,
    m: &AppModel,
    tracks: &[Track],
    offset: usize,
    count: usize,
) -> Vec<Item> {
    let Some(book) = ui.book(tracks, &m.navigation.filter) else {
        return vec![];
    };
    let l = ui.page_chapters(m, tracks, &book);
    let buttons = page_buttons(m, tracks, &book, &l);
    let end = (buttons.len() + l.chapters.len()).min(offset.saturating_add(count));
    (offset..end)
        .filter_map(|row| match row.checked_sub(buttons.len()) {
            Some(chapter) => chapter_row(&l, chapter),
            None => buttons.get(row).cloned(),
        })
        .collect()
}

fn page_buttons(m: &AppModel, tracks: &[Track], book: &Book, l: &Listening) -> Vec<Item> {
    let begun = place(m, tracks, book).is_some();
    buttons(
        begun,
        finished(m, tracks, book),
        chapters_button(m, book, l),
    )
}

/// Hide Chapters or Show Chapters, for a book whose files have marks inside (Y2Reborn #322): `l`
/// is the page's own, kept between frames, as this is asked for every row (Y2Linux #192).
fn chapters_button(m: &AppModel, book: &Book, l: &Listening) -> Option<Item> {
    let hidden = m.library.shelf.whole.contains(&book.key);
    (hidden || l.chapters.len() > book.parts.len()).then(|| {
        let label = if hidden {
            "Show Chapters"
        } else {
            "Hide Chapters"
        };
        Item::new(label, "book_whole")
    })
}

/// The buttons above a book's chapters: Continue (or Play), and Start Over
/// once it is begun or finished; `chapters`: hide or show them.
fn buttons(started: bool, finished: bool, chapters: Option<Item>) -> Vec<Item> {
    let mut rows = vec![if started {
        Item::new("Continue", "book_resume")
    } else {
        Item::new("Play", "book_resume")
    }];
    if started || finished {
        rows.push(Item::new("Start Over", "book_restart"));
    }
    rows.extend(chapters);
    rows
}

/// Chapter `n` of a book's page: its title and length.
fn chapter_row(l: &Listening, n: usize) -> Option<Item> {
    let chapter = l.chapters.get(n)?;
    let (_, ms) = l.chapter_span(n).unwrap_or((0, 0));
    Some(
        Item::new(chapter.title.clone(), format!("chapter:{n}")).with_secondary(if ms > 0 {
            components::time(ms)
        } else {
            String::new()
        }),
    )
}

/// The book page, drawn like an album page: cover, title, author, where
/// the listener is, the buttons, then the chapters (the current one in the
/// accent colour).
pub(crate) fn book_page(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    tracks: &[Track],
    interactive: bool,
) {
    let accent = ui.accent();
    let book = ui.book(tracks, &m.navigation.filter);
    let episode = book.as_ref().is_some_and(|b| b.podcast);
    let title = if episode { "Episode" } else { "Audiobook" };
    components::status_bar(c, ui, m, title, true);
    let Some(book) = book else {
        c.text_center(
            240.,
            180.,
            "This book is not available",
            Face::R15,
            color::MUTED,
        );
        return;
    };
    // Where the listener is, worked out once for the frame; rows are made
    // only for the chapters in view (a book may have hundreds).
    let at = place(m, tracks, &book);
    let is_finished = finished(m, tracks, &book);
    let l = ui.page_chapters(m, tracks, &book);
    let buttons = buttons(at.is_some(), is_finished, chapters_button(m, &book, &l));
    let pills = buttons.len();
    let count = pills + l.chapters.len();
    let focus = m.navigation.focus.min(count.saturating_sub(1));
    // The header stays; only the chapters under it scroll (8.37).
    let first = components::header_list_first(focus, pills, count, m.navigation.scroll);
    let current = at.and_then(|(part, pos)| l.chapter_at(part, pos));
    let range = components::header_list_rows(ui, first, pills, count);
    let rows_at = c.draw.len();
    for index in range {
        let chapter = index - pills;
        let Some(row) = chapter_row(&l, chapter) else {
            break;
        };
        let y = components::header_list_y(index, pills, first);
        let selected = interactive && index == focus;
        if selected {
            components::focus_row(c, 10., y + 1., WIDTH - 20., 50.);
        }
        c.text_mid_center(
            34.,
            y + 26.,
            &(chapter + 1).to_string(),
            Face::R11,
            if selected { color::TEXT } else { color::DIM },
        );
        let face = if selected { Face::S15 } else { Face::R15 };
        let tint = if current == Some(chapter) {
            accent
        } else {
            color::TEXT
        };
        let tail = text::width(Face::R11, &row.secondary) + 20.;
        c.text_mid(58., y + 26., 360. - tail, &row.label, face, tint);
        c.text_mid_right(
            WIDTH - 28.,
            y + 26.,
            &row.secondary,
            Face::R11,
            if selected { color::TEXT } else { color::DIM },
        );
    }
    components::header_list_motion(c, rows_at, first, count - pills, accent);
    // The header over the list: a chapter gliding up passes under it.
    c.rect(0., 38., WIDTH, components::PAGE_LIST_TOP - 38., color::BG);
    {
        let art = book.art.and_then(|i| tracks.get(i).map(|t| (i, t)));
        cover_rounded(c, ui, art, 24., 44., 104., 9.);
        c.text_mid(144., 72., 316., &book.title, Face::S25, color::TEXT);
        c.text_mid(144., 98., 310., &book.author, Face::R15, color::TEXT);
        // The author stands above: a new book's line is its length alone.
        let mut line = match at {
            None if !is_finished => {
                let parts = components::count(l.chapters.len(), "chapter", "chapters");
                if book.duration_ms > 0 && l.chapters.len() < 2 {
                    length(book.duration_ms)
                } else if book.duration_ms > 0 {
                    format!("{} · {parts}", length(book.duration_ms))
                } else {
                    parts
                }
            }
            _ if is_finished => FINISHED.into(),
            _ => place_line(&book, &l, at),
        };
        // A book of one piece says it in its line already.
        if let Some((done, total)) = at
            .filter(|_| l.chapters.len() > 1)
            .and_then(|(part, pos)| l.progress(part, pos))
            .filter(|(d, t)| *t > *d)
        {
            line += &format!(" · {} left", length(total - done));
        }
        c.text_mid(144., 119., 310., &line, Face::R11, color::MUTED);
        let labels: Vec<(&str, bool)> = buttons
            .iter()
            .enumerate()
            .map(|(i, r)| (r.label.as_str(), focus == i))
            .collect();
        pill_row(c, 144., 134., &labels, interactive);
    }
}

/// What Now Playing shows for a book: chapter title, book, author, the
/// chapter's start and length, and the book's place and length.
pub(crate) struct BookNow {
    pub chapter: String,
    pub book: String,
    pub author: String,
    pub chapter_start: u64,
    pub chapter_ms: u64,
    pub done_ms: u64,
    pub total_ms: u64,
    pub speed: f32,
    /// The chapter's number (from 0) and how many the book has.
    pub index: usize,
    pub count: usize,
}
impl BookNow {
    /// Where in the chapter `position_ms` (of the part) is.
    pub fn elapsed(&self, position_ms: u64) -> u64 {
        position_ms
            .saturating_sub(self.chapter_start)
            .min(self.chapter_ms)
    }
    /// "23 % · 16 h 7 min left" (empty while the book's length is unknown).
    pub fn left(&self) -> String {
        (self.done_ms * 100)
            .checked_div(self.total_ms)
            .map(|percent| {
                format!(
                    "{percent} % · {} left",
                    length(self.total_ms.saturating_sub(self.done_ms))
                )
            })
            .unwrap_or_default()
    }
}
pub(crate) fn now(m: &AppModel) -> Option<BookNow> {
    let (l, part) = m.book_part()?;
    let at = l.chapter_at(part, m.position_ms)?;
    let (start, ms) = l.chapter_span(at)?;
    let (done, total) = l.progress(part, m.position_ms).unwrap_or((0, 0));
    Some(BookNow {
        chapter: l.chapters[at].title.clone(),
        book: l.title.clone(),
        author: l.author.clone(),
        chapter_start: start,
        chapter_ms: ms,
        done_ms: done,
        total_ms: total,
        speed: l.speed,
        index: at,
        count: l.chapters.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_read_as_hours_and_minutes() {
        assert_eq!(length(40_000), "40 s");
        assert_eq!(length(41 * 60_000), "41 min");
        assert_eq!(length(9 * 3_600_000 + 41 * 60_000), "9 h 41 min");
        assert_eq!(length(2 * 3_600_000), "2 h");
    }
}
