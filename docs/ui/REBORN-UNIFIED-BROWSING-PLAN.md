# Reborn: one way to browse every kind of media

Owner request, 2026-12-29: people complain that videos and podcasts can't be browsed the way music can (no
folder view and so on). Make every kind of media look and behave the same, and collect what the open issues
of both repositories say about UI and UX.

**In releases since Beta 10.** Approved by the owner on 2026-12-29. What was built differently from the plan is in
[section 8](#8-as-built). The state described in section 2 was read at Reborn `42f5ba05` and Y2Linux `d947179e` (Beta 9.3.81);
issues read on 2026-12-29 (46 open in Y2Reborn, 13 in Y2Linux). "Rendered" means drawn with
`reborn-preview` from fixture data on the computer, not seen on a player.

## 1. The short version

- Music has a menu of views, folders, sorting, letters and search. Audiobooks have one list. Videos have one
  flat list. Podcasts have nothing: they are songs, or audiobooks if the listener files them there.
- The cause is in the code: music goes through one list engine (`catalog.rs`), while Audiobooks and Videos
  each have their own, so a feature added to music never reaches them.
- Plan: **four shelves with one behaviour** (Music, Audiobooks, Podcasts, Videos). Each has the same start
  page, folder view, rows, hold menu, resume and search. Only the names of the views differ.
- Order: fix the dead ends, move everything onto one engine, then Videos, Audiobooks, Podcasts, search, and
  last the smaller requests from the issues.

## 2. How it is today

| | Music | Audiobooks | Videos | Podcasts |
| --- | --- | --- | --- | --- |
| Opens as | menu of views | the books (Cover Flow or list) | flat list | no place of its own |
| Folder view | yes | no (series only) | **no** | only as songs, in Music › Folders |
| Order | several, numbers in order | in progress, new, finished | A to Z as plain text: **Episode 10 before Episode 2** | as songs |
| Fast wheel and letters | yes | fast, no letters | **neither** | as songs |
| Recently added | yes | no | no | as songs |
| Search | yes | yes | **no** | as songs |
| Resumes | the session | per book, shown on the row | per film, **shown nowhere** | no |
| Finished mark | not needed | yes | no | no |
| Hold menu | right for songs | right for books, but titled "Options" | **the song menu** | song menu |
| Empty page | right | "No Music Yet" | "No Music Yet" | none |

Where it comes from:

- `rows.rs` picks the source of the rows by screen in four functions (`rows`, `row_count`, `row_at_plain`,
  `visible_rows`), with a branch each for Audiobooks and Videos.
- `folders.rs` indexes only `is_music()` files. Recently Added filters the same way; search finds music, playlists and audiobooks.
- `views_videos::films` sorts by lower-case title. `actions.rs` speeds up only catalog lists, Audiobooks and
  the time zones; `lettered` knows only music.

### Faults found on the way

1. **A film's hold menu leads to a dead end.** Go to Album opens an empty page saying "No Music Yet, connect
   Y2 to a computer" (rendered). Go to Artist filters the same way.
2. **A playing film's menu is the song's**: Shuffle (which films ignore), Lyrics, Go to Album.
3. **A film row shows its length twice**, "45 min" and "45:00" (rendered).
4. **Episodes sort wrongly** (1, 10, 2; rendered).
5. **Film resume exists but nobody can see it.** Y2Reborn #330 asks for it although `state/videos.json` has
   kept each film's place since 2026-11-12. The place is written only when the film is left, so a crash
   while it plays may lose it.
6. **Y2Linux #208**: Scrub Track on the middle button "does nothing" (9.3.73). The command and its screen
   exist in `scrub.rs`, so this looks like a bug, not a missing feature. Not reproduced yet.

## 3. The design

### One start page per shelf

| Shelf | Rows, in this order |
| --- | --- |
| Music | Artists · Albums · Songs · Genres · Folders · Recently Added · Recently Played · Most Played (as today) |
| Audiobooks | **Continue** · Books · Series · Authors · Folders · Recently Added |
| Podcasts | **Continue** · Shows · Latest Episodes · Folders |
| Videos | **Continue** · All Videos · Folders · Recently Added |

- **Continue** names the last unfinished item and what is left ("Dune · 58 h left"). It is there only when
  something is in progress, stands first and has the focus: Home → Audiobooks → Select plays on. Today that
  takes one step more (shelf, book, Continue).
- A view with nothing in it is left out (no Series row without a series).
- Books keeps today's order and Cover Flow. Sort options for Audiobooks stay on the not-planned list
  (Y2Reborn #27): Authors and Folders are views, not sort settings.

### One folder view

- The same page as Music › Folders: folders first with a count ("12 videos"), then files, numbers in order.
- It lists only its shelf's files. A film lying in a music folder shows up under Videos › Folders.
- For the three new ones, both storages are shown together, as Y2Reborn #305 asks, and the shelf's own
  folder (`Videos`, `Audiobooks`, `Podcasts`) is skipped, so Videos › Folders opens on `Shows`, `Films`. If
  both storages have a folder of the same name, the row says which one it is on.
- Music › Folders keeps its Internal Storage / SD Card page; people know it.
- Playing a file goes on through that folder, as it does for songs.

### One row

Cover, title, second line, and one value on the right. The second line says the most useful thing:

| State | Second line | Right |
| --- | --- | --- |
| New | author, show or folder | length |
| In progress | "23 min left", with a thin progress line | length |
| Finished | "Finished" or "Watched" | length |
| Can't play | "Can't play · HEVC (H.265)" (as today) | length |

### One hold menu

Titled with the item's name, always in this order. A row that makes no sense for the item is left out.

| Group | Song | Book, episode | Video |
| --- | --- | --- | --- |
| Play | Play Next, Add to Queue | Continue or Play, Start Over | Continue or Play, Start Over |
| Keep | Favorites, Add to Playlist… | none | none |
| Go to | Album, Artist, Folder | Author or Show, Folder | Folder |
| State | none | Mark as Finished, Forget Progress | Mark as Watched, Forget Progress |
| Manage | Select Songs…, Delete… | Delete… | Delete… |

Favorites and playlists are for songs. A film already in a playlist stays there and still plays.

### One Now Playing menu

Every kind has Up Next, Sleep Timer and Go to Folder. Songs add Shuffle, Repeat and Lyrics; books and episodes
add Chapters and Speed; videos add Start Over and later Subtitles and Sound Track (Y2Reborn #313).

### Search and empty pages

- Search gets sections for Podcasts and Videos beside the one Audiobooks has, each with See All.
- Each shelf has its own empty text ("No Videos Yet", and where to copy them).

### Podcasts without the internet

- A file is an episode when a `Podcasts` folder holds it or its genre says Podcast: the same rule as for
  audiobooks. The folder is the show. Episodes leave Songs, Albums and shuffles.
- Everything else comes from audiobooks: resume, speed, chapters, finished.
- This is what Y2Reborn #257, #296 and a comment in #19 ask for: people who sync from a computer. Feeds and
  downloads stay after 1.0 as a plugin, which can later write into the same folder.

## 4. How it is built

1. **One kind per file.** `Track::kind()` returns Music, Book, Podcast or Video, worked out from path and tags
   and never stored, so no rescan and no database change. `is_music()` and the others stay as shortcuts.
2. **One list engine.** `Catalog` builds the rows for all shelves; the folder index is kept per kind. The
   Audiobooks and Videos branches in `rows.rs` go.
3. **No new `Screen` values.** An older version can't read them and would drop the saved session after Restore
   Previous System. New pages are existing screens with a filter: `Videos` + "folder:…", `Audiobooks` +
   "podcasts". The code read today ignores a filter it doesn't know on those two screens and shows the plain
   list.
4. **State stays readable by older versions.** `videos.json` keeps its shape (path → position), because an old
   version that can't read it starts from an empty list. "Watched" and podcast progress get files of their own.
5. **Skins keep drawing.** The shelves use the layouts skins already have (`videos`, `audiobooks`, `folders`,
   `list`); the new `podcasts` name falls back to `list`. Start pages are ordinary lists.
6. **Speed.** Measured with `reborn-bench` before and after, with 120 000 songs and 200 books of many files.

## 5. Phases

Each phase can be released alone, passes the platform gate, and gets previews for its screens (Videos has none
today).

| Phase | What | Closes or answers | Done when |
| --- | --- | --- | --- |
| **0. Dead ends** | Faults 1 to 4; menu titles; empty texts; reproduce #208 | part of #330, L#208 | no menu row on any kind leads to an empty page (a test walks them all) |
| **1. One engine** | `kind()`, catalog and folder index per kind; nothing visible changes | none | previews identical to before, bench no slower |
| **2. Videos** | start page, folders, Continue, progress on rows, Watched, place saved while playing | #330, #305 | checked on a player: resume after restart, both storages, a card taken out |
| **3. Audiobooks** | start page, authors, folders, letters | part of L#190 | the 200-book library scrolls as fast as today |
| **4. Podcasts** | the local shelf | #296, local part of #19 | episodes gone from Songs and shuffle, resume and speed work |
| **5. Search** | the three new sections | none | live results no slower with 120 000 songs |
| **6. Requests** | section 6, "with this work" | see there | each one on its own |

Phase 0 is all fixes and can go into the next release. **Phases 2 to 5 change the feature baseline** (Videos are
"Early: Fixes only", podcasts are listed After 1.0), so `FEATURE-BASELINE.md` has to be changed first, and the
roadmap audit in Y2Linux `AGENTS.md` applies if you count this as a milestone.

## 6. What the open issues say about UI and UX

R = Y2Reborn, L = Y2Linux.

### Solved by phases 0 to 5

| Issue | Asks for |
| --- | --- |
| R#330 | videos by folder, remember the place |
| R#305 | video folders, both storages together |
| R#296 | podcasts and audiobooks apart from music (audiobooks already are, when recognised) |
| R#19 | podcasts (the local part; #257 was closed into it) |
| L#208 | scrubbing on the middle button |

### With this work (phase 6), because they touch the same menus and lists

| Issue | Asks for | Suggestion |
| --- | --- | --- |
| R#298, R#304 | delete files on the player; see which files a scan couldn't read | Delete… in the hold menu with a question first; a list page under Settings › Library. You already said yes to #298 |
| L#154 | choose the artist when a song has several | Go to Artist opens a short list when there is more than one |
| R#251, R#252 | Play/Pause plays the highlighted album; hide Play All / Shuffle All | do both together: the first makes the second safe |
| R#329 | put several artists or albums into the queue at once | Select Songs… also for albums, artists and genres |
| L#195 | favorite artists on top | same heart as songs, a Favorites group first in Artists |
| L#86, R#324, R#300 | Artists and Album Artists together; compilations; ";" in Album Artist | decide as one: "Album Artists" as its own row in Music, with the tag split |
| R#285, R#320, R#255 | sort genres by size; keep "The"; full release date | one Sort page under Browsing instead of three more switches |
| R#322 | a chaptered book as one item | a Chapters switch on the book's page |
| R#334 | hide Now Playing on Home | a switch in Home Menu like the others |
| L#190 | cover changes while scrolling books in a series | needs the reporter's skin: Reborn's own list has a cover on each row |

### Wanted, but separate from this

| Issue | Asks for |
| --- | --- |
| R#313 | subtitle and sound track choice (the menu leaves room for it) |
| R#165 | long titles scroll (R#125 was closed into it; best done once for all rows) |
| L#185, R#303 | output in the Quick Menu; hide the battery number |
| R#187, R#233 | automatic sleep timer; volume step |
| R#302, R#249 | wheel starts sooner; sharper text |
| R#317 | flip the cover in Cover Flow (more Cover Flow modes are on the not-planned list) |
| R#328, R#229, R#287, R#293 | voice search; mixes; FM; Hebrew: each a project of its own |
| R#152, R#173, R#309, R#311, R#314, L#186 | skins and the skin format |

**What repeats:** things that work for music are expected everywhere; people want to reach an item in fewer
presses; and features that exist aren't found (film resume, video folders on both storages).

## 7. Decisions for the owner (all three approved as recommended, 2026-12-29)

1. **Does every shelf open on a start page?** Recommended: yes, with Continue first. It is what makes the
   shelves feel alike. The cost: browsing to another book takes one press more than today.
2. **Local podcasts before 1.0?** Recommended: yes, the local shelf only. It reuses the audiobook code, and it
   is the part people ask for who already sync from a computer.
3. **Order of episodes in a show?** Recommended: newest file first, unfinished ones on top. To be checked with a
   real synced folder, because copying can give every file the same date.

## 8. As built

- **One shelf module instead of one list engine.** Music keeps `catalog.rs`; Audiobooks, Podcasts and Videos share
  `crates/reborn-ui/src/shelves.rs` (pages, folders, Continue, rows kept between frames). Moving them into the
  catalog would have changed the index that 120 000 songs depend on for lists that hold hundreds.
- **An episode is a book of one file** (`Track::podcast` with `Track::book`), so resume, speed and the finished mark
  are the audiobooks' own code and `books.json` keeps them. Older versions leave unknown entries alone.
- **Films' places** are in the model (`reborn_core::films`). `videos.json` is unchanged; when a film was last seen and
  whether it is watched are in `videos-seen.json`. The place is noted every minute while a film plays. A film counts
  as watched in its last twentieth, between 15 seconds and 5 minutes.
- **An Audiobooks folder wins over the genre Podcast**: people who kept podcasts there find them where they were.
- **Phase 6.** Go to Artist asks when a song has several (`list_actions.rs`). Delete… is in the hold menu of songs,
  films, episodes and books of one file; it asks first, shows the file's name, and only removes a plain file of a
  storage that is in the player (`app/reborn/src/files.rs`), never the one playing. Whole albums, artists and genres
  can be selected together. Favorite artists stand first in Artists (kept in the settings). Album Artists has its own
  row in Music while Artists lists everyone and the two differ; "A; B" in the album artist is two names. Browsing has
  a Sorting page; Play and Shuffle All can be left out. A book with chapters inside its files can hide them.
- **Left out:** the full release date (R#255) needs a new column in the library and every file's tags read again, so
  it waits for a change that rereads them anyway. L#190 needs the reporter's skin.
- **Found on the player:** Podcasts on Home opened nothing (every place on Home is opened by a test now); an `.m4b`
  that keeps its cover as a picture track stood among the films; a film without tags showed its file's ending and
  "Unknown"; an album emptied by a delete said to copy music. Scrub Track (L#208) works, but a button change is lost
  when Back is pressed before Save Changes, which is below the rows in view: Back stops there first.
- **Second round on the player:** a list of artists at rest left the round corners of the row above it over the page
  title (in every release so far: the corners were given their colour again after the row was hidden). Films still
  showed the file's ending, because the scan stores the file's name as the title. An episode of one piece had its name
  twice on Now Playing, chapter rows in its menu and "Unknown" on Home.
