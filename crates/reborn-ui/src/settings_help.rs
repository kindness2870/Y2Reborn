//! What every setting does, in words (Settings v2, docs/ui/REBORN-SETTINGS-V2-PLAN.md): the one
//! line under a settings page for the row in focus (`hint`), the longer text that holding Select
//! on a row shows (`more`) and the way back to how the player came (`restore`). A new settings row
//! gets its entry here in the same change; `tests::every_settings_row_is_explained` fails without.
use crate::Ui;
use reborn_core::{AppModel, Effect, Screen, Settings};

/// One setting's words: its key (a `*` at the end matches every key that starts so), the line
/// under its page and what holding Select shows.
struct Help {
    key: &'static str,
    hint: &'static str,
    more: &'static str,
}

const fn help(key: &'static str, hint: &'static str, more: &'static str) -> Help {
    Help { key, hint, more }
}

/// Every settings row, place by place. Hints fit two lines under a page (one on the root).
const HELP: &[Help] = &[
    // ------------------------------------------------------------------ the root
    help("bluetooth", "Pair devices and adjust sound quality.", ""),
    help("wifi", "Connect to a Wi-Fi network.", ""),
    help("audio", "Adjust sound, playback and audio output.", ""),
    help(
        "theme",
        "Choose a skin or download more.",
        "Reborn and Reborn Light are built in. Open Get Skins to download more over Wi-Fi, or \
         copy skins to the Skins folder on Internal Storage. Hold Select on an installed skin \
         to update or remove it.",
    ),
    help(
        "customize:browsing",
        "Choose what appears on Home and in lists.",
        "",
    ),
    help("display", "Adjust brightness and save battery.", ""),
    help("customize", "Set up buttons, scrolling and vibration.", ""),
    help("library", "Manage music, storage, sharing and Last.fm.", ""),
    help("update", "Set the clock or reset settings.", ""),
    // ------------------------------------------------------------------ Wi-Fi
    help(
        "wifi_power",
        "Turn Wi-Fi off when you don't need it to save battery.",
        "",
    ),
    help("wifi_other", "Join a network that hides its name.", ""),
    help("wifi_scan", "Look for networks nearby.", ""),
    // ------------------------------------------------------------------ Bluetooth
    help(
        "bt_power",
        "Turn Bluetooth off when you don't need it to save battery.",
        "",
    ),
    help(
        "bt_scan",
        "Put your headphones in pairing mode, then search.",
        "",
    ),
    help(
        "bt_codecs",
        "Choose a Bluetooth audio codec.",
        "A codec compresses audio for Bluetooth. Your player and headphones must both support \
         it. Leave this on Auto unless you want to try a specific codec.",
    ),
    help(
        "codec_preference",
        "Auto chooses a codec both devices support.",
        "Try another codec if the sound cuts out or you prefer how it sounds. Changes take \
         effect when playback pauses or stops. Your headphones reconnect once.",
    ),
    help(
        "sbc_abr",
        "Lower the bit rate when the signal weakens to help prevent dropouts.",
        "",
    ),
    help(
        "aac_abr",
        "Lower the bit rate when the signal weakens to help prevent dropouts.",
        "",
    ),
    help(
        "ldac_abr",
        "Lower the bit rate when the signal weakens to help prevent dropouts.",
        "",
    ),
    help(
        "aac_quality",
        "High uses more battery and needs a stronger signal.",
        "High encodes audio at up to 320 kbit/s. It uses more processing power, so the player \
         may get warmer and the battery drains faster. Standard is the default.",
    ),
    help(
        "ldac_quality",
        "Higher quality needs a stronger signal. Keep the player nearby.",
        "For the highest LDAC setting, keep your headphones close to the player and away from \
         Wi-Fi interference. If the sound cuts out, lower the quality or turn on Auto Rate.",
    ),
    // ------------------------------------------------------------------ Sound
    help(
        "equalizer",
        "Choose a preset or headphone profile, or adjust individual bands.",
        "Adjust bass, vocals and treble, or choose a profile for your headphones. The player \
         remembers separate EQ settings for the speaker, headphone jack and each Bluetooth \
         device. It switches settings when you change outputs.",
    ),
    help(
        "replay_gain",
        "Keep songs at a similar volume using ReplayGain.",
        "ReplayGain tags tell the player how much to adjust the volume of each song or album. \
         Files without these tags play at their original volume.",
    ),
    help(
        "balance",
        "Adjust the volume of the left and right channels.",
        "Move the balance left to make the right side quieter, or right to make the left side \
         quieter. Center keeps both sides equal.",
    ),
    help(
        "playback",
        "Choose how one song ends and the next begins.",
        "",
    ),
    help(
        "output_page",
        "Choose an audio output and adjust wired headphone settings.",
        "",
    ),
    help(
        "gapless",
        "Play songs back to back without a pause.",
        "Use Gapless Playback for live albums, DJ mixes and classical works that span several \
         tracks. The next track starts as soon as the current one ends.",
    ),
    help(
        "crossfade",
        "Fade one song out as the next fades in.",
        "Crossfade overlaps the end of one song with the start of the next. Try it for \
         playlists. For albums recorded as one continuous performance, use Gapless Playback.",
    ),
    help(
        "keep_playing",
        "When the queue ends, go on with songs that fit.",
        "After the last song, the player adds songs from your library that go with what you \
         heard. It doesn't apply with Repeat on, or to audiobooks, podcasts and radio.",
    ),
    help(
        "find_lyrics",
        "Look for lyrics online when a song has none.",
        "When you open Lyrics on Wi-Fi, the player sends the song's artist, title, album and \
         length to lrclib.net, a free service. You don't need an account. What it finds is kept \
         on the player. If the words are wrong, hold Select in Lyrics and choose Wrong Lyrics.",
    ),
    help("listening_history", "Choose what For You learns from.", ""),
    help(
        "learn",
        "Remember what you play to make your mixes.",
        "The player notes which songs you play, finish and skip. This record stays on the player \
         and isn't part of error reports. Turn it off to stop learning. What it already knows \
         stays until you clear it.",
    ),
    help(
        "outside_music",
        "Suggest music that isn't on this player.",
        "Over Wi-Fi, the player sends the names of artists and songs you like to Last.fm and gets \
         similar ones back. You don't need an account. Find the suggestions in For You.",
    ),
    help(
        "lastfm_import",
        "Learn from the plays in your Last.fm account.",
        "",
    ),
    help(
        "confirm:clear_history",
        "Start over with an empty history.",
        "",
    ),
    help(
        "output_set:wired",
        "Use the headphone jack or, if enabled, the speaker.",
        "",
    ),
    help(
        "output_set:*",
        "Play audio through this Bluetooth device.",
        "",
    ),
    help(
        "speaker",
        "Use the speaker when wired headphones are unplugged.",
        "Turn this on to use the speaker when wired headphones are unplugged. Leave it off to \
         keep the speaker silent.",
    ),
    help(
        "hp_level",
        "Set the gain for wired headphones.",
        "Try Low for earphones and in-ear monitors, Medium for most headphones or High for \
         headphones that need more power. The player adjusts the volume to keep the current \
         level similar. Higher gain raises the maximum available volume.",
    ),
    help(
        "dac_filter",
        "Choose how the DAC filters high frequencies.",
        "The difference is subtle and may be hard to hear. Fast is the usual setting. Slow can \
         soften the treble slightly. NOS bypasses the filter.",
    ),
    // ------------------------------------------------------------------ Equalizer
    help("eq_preset:flat", "Play music as it was recorded.", ""),
    help("eq_preset:bass", "More weight in the low notes.", ""),
    help("eq_preset:vocal", "Bring voices forward.", ""),
    help("eq_preset:treble", "More sparkle in the high notes.", ""),
    help("eq_custom", "Set each band yourself.", ""),
    help("eq_profile", "Use a profile made for your headphones.", ""),
    help("eq_profile_file:*", "Select to use this profile.", ""),
    help(
        "eq_profile_saved",
        "Its file is gone, but the player kept the profile.",
        "",
    ),
    help("eq_band:*", "Select to change this band.", ""),
    help("eq_reset", "Set every band back to 0 dB.", ""),
    // ------------------------------------------------------------------ Display & Battery
    help(
        "brightness",
        "Press Select, turn the wheel, then press Select to save.",
        "",
    ),
    help(
        "screen_timeout",
        "Set how long the screen stays on after a button press.",
        "Music keeps playing when the screen turns off. A shorter timeout saves battery. Choose \
         Never to keep the screen on.",
    ),
    help(
        "smooth_scrolling",
        "Slide smoothly between rows, even when using a skin.",
        "Turn this on to animate each step as you scroll. Turn it off to jump straight to the \
             next row.",
    ),
    // ------------------------------------------------------------------ Battery
    help(
        "battery_saver",
        "Dim the screen, shorten the timeout and stop animations.",
        "Battery Saver limits brightness to 30%, turns the screen off after 15 seconds and \
         stops animations. Playback continues as usual. Choose At 15 % to start automatically. \
         Your display settings return when Battery Saver turns off.",
    ),
    // ------------------------------------------------------------------ Buttons & Wheel
    help(
        "customize:buttons",
        "Assign buttons for menus, Now Playing and when the screen is off.",
        "Choose a layout or change individual buttons. Save your changes, then use the new \
         controls to confirm. Otherwise, the previous layout returns.",
    ),
    help(
        "customize:buttons:hold",
        "Set how long to hold a button to trigger its second action.",
        "",
    ),
    help(
        "wheel_click",
        "Hear a soft click as you turn the wheel when music isn't playing.",
        "The wheel clicks once per step. Clicks stop while music plays.",
    ),
    help(
        "choose:haptics",
        "Feel a short vibration with each button press.",
        "The player vibrates briefly to confirm each press. This uses a little extra battery.",
    ),
    help(
        "customize:scrolling",
        "Adjust letter jumps, list wrapping and smooth scrolling.",
        "",
    ),
    help(
        "customize:haptics",
        "A short buzz on button presses and wheel steps.",
        "Haptics lets the player buzz briefly as you press a button or turn the wheel through a \
         list, each set on its own.",
    ),
    help(
        "choose:wheel_haptics",
        "A short buzz on each wheel step through a list.",
        "Wheel Haptics lets the player tick as the wheel moves from one row to the next, so you \
         feel each step. Spinning fast ticks less often rather than buzzing. It costs a little \
         battery.",
    ),
    help(
        "choose:wrap_around",
        "Return to the top when you scroll past the last item.",
        "Choose Menus Only to wrap around in Home, Music and Settings. Long library lists will \
         still stop at the first and last items.",
    ),
    help(
        "customize:fast_scrolling",
        "Adjust how you jump between letters in long lists.",
        "",
    ),
    help(
        "letters_start",
        "Set how fast to spin the wheel to jump by letter.",
        "In Songs, Artists, Albums and Folders, spin the wheel to skip by letter. Choose Easier \
         for a short, gentle spin or Harder if you often skip letters by accident.",
    ),
    help(
        "letters_stay",
        "Set how long you can keep browsing by letter after you stop.",
        "While a letter is visible, each wheel step moves one letter forward or back. A longer \
         delay gives you more time to go back if you overshoot. A shorter delay returns to \
         normal scrolling sooner.",
    ),
    help(
        "letters_album_views",
        "Jump by letter in Albums and Cover Flow.",
        "Turn this off to browse by cover. A fast spin moves two albums at a time in Albums and \
         Cover Flow. You can still jump by letter in other lists.",
    ),
    // ------------------------------------------------------------------ Home Menu
    help("home_audiobooks", "Show this on Home.", ""),
    help("home_pin:*", "Show this on Home.", ""),
    help(
        "home_show:now_playing",
        "Show this on Home. It always stands first.",
        "",
    ),
    help("home_show:*", "Show this on Home.", ""),
    // ------------------------------------------------------------------ Last.fm
    help(
        "lastfm_connect",
        "Scan a code with your phone and allow access.",
        "",
    ),
    help(
        "lastfm_password",
        "Type your Last.fm name and password on the player.",
        "",
    ),
    help(
        "scrobble_log",
        "Also keep a list of what you played in a file on the player.",
        "",
    ),
    help("lastfm_account", "The account your listening goes to.", ""),
    help(
        "lastfm_scrobble",
        "Add the songs you play to your Last.fm profile.",
        "",
    ),
    help(
        "lastfm_now_playing",
        "Show the song that is playing on your profile.",
        "",
    ),
    help(
        "lastfm_send",
        "Send the plays that are still waiting on the player.",
        "",
    ),
    help(
        "lastfm_disconnect",
        "Sign out on this player. Your profile stays.",
        "",
    ),
    // ------------------------------------------------------------------ Home & Lists, Music & Storage
    help("home_menu", "Choose and reorder items on Home.", ""),
    help(
        "album_view",
        "Browse albums and audiobooks by cover or in a list.",
        "Turn the wheel to flip through covers. Turn Cover Flow off to see a list with smaller \
         covers, which can be quicker for large libraries.",
    ),
    help(
        "album_order",
        "Sort albums by title or group them by artist.",
        "",
    ),
    help(
        "choose:artist_albums",
        "Choose the album order for each artist in both views.",
        "",
    ),
    help(
        "artists_list",
        "Show all credited artists or only album artists.",
        "All Artists includes guests and other artists credited on individual songs. Choose \
         Album Artists for a shorter list based on album credits.",
    ),
    help(
        "customize:sorting",
        "Sort albums and genres, and choose whether to ignore “The”.",
        "",
    ),
    help(
        "genres_by_size",
        "Sort genres alphabetically or by song count, highest first.",
        "",
    ),
    help("sort_articles", "Sort “The Wall” under W instead of T.", ""),
    help(
        "play_rows",
        "Show Play All and Shuffle All at the top of music lists.",
        "These shortcuts appear in albums, artists, genres and folders. Hide them to start each \
         list with the music. Press Play/Pause to play the highlighted item or pause it if it's \
         already playing.",
    ),
    help(
        "unread_files",
        "See which files the last scan couldn't read.",
        "",
    ),
    help(
        "audiobook_series",
        "Group books by series and show them in reading order.",
        "",
    ),
    help(
        "fm_radio",
        "Show FM in Radio. Hide it if your player doesn't support FM.",
        "",
    ),
    help(
        "scan_library",
        "Scan every folder again if music is missing.",
        "The player checks for new or changed files after transfers from a computer or Wi-Fi \
         Share. If music is still missing, choose Scan for Music. A full scan can take a few \
         minutes.",
    ),
    help("storage", "Check free space and manage your SD card.", ""),
    help(
        "wifi_share",
        "Copy music from a phone or computer over Wi-Fi.",
        "",
    ),
    help("lastfm", "Share your listening history with Last.fm.", ""),
    // ------------------------------------------------------------------ System
    help(
        "software_update",
        "Check for Y2Linux updates and install them over Wi-Fi.",
        "",
    ),
    help(
        "device_name",
        "Set the name other devices see for this player.",
        "",
    ),
    help(
        "date_time",
        "Set the time zone and clock. The clock syncs over Wi-Fi.",
        "",
    ),
    help("time_zone", "Choose your local time zone.", ""),
    help("tz_auto", "Find the time zone over Wi-Fi.", ""),
    help("date_field:*", "Select to change it.", ""),
    help("date_set", "Set the clock to this date and time.", ""),
    help("update_notifications", "Say when a new version is out.", ""),
    help("whats_new", "Read what changed in this version.", ""),
    help(
        "whats_new_after_update",
        "Open What's New by itself after an update.",
        "",
    ),
    help(
        "report_toggle",
        "Send a report by itself when something goes wrong.",
        "",
    ),
    help(
        "report_info",
        "See what is in a report and what is left out.",
        "",
    ),
    help(
        "report_send",
        "Send a report about a problem you just had.",
        "",
    ),
    help(
        "report_topic:*",
        "Say what the report is about. It holds the same logs either way.",
        "",
    ),
    help(
        "report_weekly",
        "Once a week, send numbers on battery use and failures. No logs, no names.",
        "",
    ),
    help("report_save", "Save a report to a file you can share.", ""),
    help(
        "report_dest:*",
        "Save the report here, in the Error Reports folder.",
        "",
    ),
    help(
        "confirm:report_new_id",
        "Marks your reports without naming you. Select for a new one.",
        "",
    ),
    help(
        "error_reports",
        "Send logs to the developer to help diagnose problems.",
        "",
    ),
    help(
        "maintenance",
        "Reset settings, forget devices or networks, or clean up the library.",
        "",
    ),
    help(
        "about",
        "View software versions, device details and licenses.",
        "",
    ),
    help(
        "confirm:reset_settings",
        "Restore Reborn's defaults. Your music and playlists stay.",
        "",
    ),
    help(
        "confirm:forget_wifi",
        "Forget all saved Wi-Fi networks and passwords.",
        "",
    ),
    help(
        "confirm:forget_bluetooth",
        "Forget all Bluetooth devices. Pair them again to reconnect.",
        "",
    ),
    help(
        "confirm:rebuild_library",
        "Rebuild the library from your files. This can take a while.",
        "",
    ),
    help(
        "confirm:clear_cache",
        "Clear saved artwork and lyrics found online.",
        "",
    ),
    help("version", "See which version of Reborn is installed.", ""),
    help(
        "value:Licenses*",
        "View licenses for Reborn and system software.",
        "",
    ),
];

/// The screens whose rows are settings: their focused row's hint goes under the page.
pub(crate) fn explained(m: &AppModel) -> bool {
    match m.screen {
        Screen::Settings
        | Screen::SettingsAudio
        | Screen::SettingsPlayback
        | Screen::Output
        | Screen::SettingsDisplay
        | Screen::Battery
        | Screen::Customize
        | Screen::SettingsLibrary
        | Screen::Maintenance
        | Screen::About => true,
        Screen::Bluetooth => m.navigation.filter == crate::pages::BT_CODECS,
        Screen::Update => m.navigation.filter.is_empty(),
        _ => false,
    }
}

fn find(key: &str) -> Option<&'static Help> {
    HELP.iter().find(|h| match h.key.strip_suffix('*') {
        Some(prefix) => key.starts_with(prefix),
        None => h.key == key,
    })
}

/// The line under a settings page for the row `key`.
pub(crate) fn hint(key: &str) -> Option<&'static str> {
    find(key).map(|h| h.hint)
}

/// The longer text about the row `key`, where there is one.
pub(crate) fn longer(key: &str) -> Option<&'static str> {
    find(key).map(|h| h.more).filter(|more| !more.is_empty())
}

/// What holding Select on the row `key` explains: the longer text, or the hint when that says it
/// all, and the setting's default (`None` for rows that are no setting of their own).
/// The Install ID row's key on Error Reports (selecting it asks for a new ID).
const INSTALL_ID_ROW: &str = "confirm:report_new_id";
/// The "more about" marker of the large Install ID page.
const INSTALL_ID: &str = "install_id";

pub(crate) fn more(key: &str) -> Option<String> {
    let help = find(key)?;
    let default = default_label(key);
    // Nothing to add to the line under the page (a place, a link): no page of its own.
    if help.more.is_empty() && default.is_none() {
        return None;
    }
    let text = if help.more.is_empty() {
        help.hint
    } else {
        help.more
    };
    Some(match default {
        Some(default) => format!("{text} Default: {default}."),
        None => text.to_owned(),
    })
}

/// How the setting behind `key` came, in words.
pub(crate) fn default_label(key: &str) -> Option<String> {
    let d = &Settings::default();
    let on_off = |on: bool| if on { "On" } else { "Off" }.to_owned();
    Some(match key {
        "replay_gain" => on_off(d.replay_gain != reborn_core::ReplayGainMode::Off),
        "learn" => on_off(d.learn),
        "outside_music" => on_off(d.outside_music),
        "keep_playing" => on_off(d.keep_playing),
        "find_lyrics" => on_off(d.find_lyrics),
        "gapless" => on_off(d.gapless_enabled),
        "crossfade" => crate::crossfade_label(d.crossfade_ms).to_owned(),
        "balance" => crate::pages::balance_label(d.balance),
        "speaker" => on_off(d.speaker),
        "hp_level" => d.hp_level.label().to_owned(),
        "dac_filter" => d.dac_filter.label().to_owned(),
        "screen_timeout" => crate::timeout_label(d.screen_timeout_seconds).to_owned(),
        "theme" => "Reborn".to_owned(),
        "smooth_scrolling" => on_off(d.smooth_scrolling),
        "letters_start" => d.fast_scroll.start_label(),
        "letters_stay" => d.fast_scroll.stay_label(),
        "letters_album_views" => on_off(d.fast_scroll.album_views),
        "battery_saver" => d.battery_saver.label().to_owned(),
        "wheel_click" => on_off(d.wheel_click == reborn_core::WheelClick::On),
        "album_view" => on_off(d.album_view == reborn_core::AlbumView::CoverFlow),
        "audiobook_series" => on_off(d.audiobook_series),
        "fm_radio" => on_off(d.fm_radio),
        "sort_articles" => on_off(!d.sort_articles),
        "play_rows" => on_off(!d.hide_play_rows),
        "album_order"
        | "artists_list"
        | "genres_by_size"
        | "choose:haptics"
        | "choose:wheel_haptics"
        | "choose:wrap_around"
        | "choose:artist_albums" => crate::customize::default_name(key)?.to_owned(),
        _ => return None,
    })
}

/// The effect that puts the setting behind `key` back to how it came, while it is not.
pub(crate) fn restore(m: &AppModel, key: &str) -> Option<Effect> {
    let (s, d) = (&m.settings, &Settings::default());
    let differs = |same: bool| (!same).then_some(());
    Some(match key {
        "replay_gain" => {
            differs(s.replay_gain == d.replay_gain)?;
            Effect::SetReplayGain(d.replay_gain)
        }
        "learn" | "outside_music" | "keep_playing" => {
            differs(match key {
                "learn" => s.learn == d.learn,
                "outside_music" => s.outside_music == d.outside_music,
                _ => s.keep_playing == d.keep_playing,
            })?;
            crate::for_you::setting(m, key)?
        }
        "find_lyrics" => {
            differs(s.find_lyrics == d.find_lyrics)?;
            Effect::SetFindLyrics(d.find_lyrics)
        }
        "gapless" => {
            differs(s.gapless_enabled == d.gapless_enabled)?;
            Effect::SetGapless(d.gapless_enabled)
        }
        "crossfade" => {
            differs(s.crossfade_ms == d.crossfade_ms)?;
            Effect::SetCrossfade(d.crossfade_ms)
        }
        "balance" => {
            differs(s.balance == d.balance)?;
            Effect::SetBalance(d.balance)
        }
        "speaker" => {
            differs(s.speaker == d.speaker)?;
            Effect::SetSpeaker(d.speaker)
        }
        "hp_level" => {
            differs(s.hp_level == d.hp_level)?;
            Effect::SetHpLevel(d.hp_level)
        }
        "dac_filter" => {
            differs(s.dac_filter == d.dac_filter)?;
            Effect::SetDacFilter(d.dac_filter)
        }
        "screen_timeout" => {
            differs(s.screen_timeout_seconds == d.screen_timeout_seconds)?;
            Effect::SetScreenTimeout(d.screen_timeout_seconds)
        }
        "theme" => {
            differs(s.theme == d.theme)?;
            Effect::SetTheme(d.theme.clone())
        }
        "smooth_scrolling" => {
            differs(s.smooth_scrolling == d.smooth_scrolling)?;
            Effect::SetSmoothScrolling(d.smooth_scrolling)
        }
        "battery_saver" => {
            differs(s.battery_saver == d.battery_saver)?;
            Effect::SetBatterySaver(d.battery_saver)
        }
        "letters_start" => {
            differs(s.fast_scroll.level() == d.fast_scroll.level())?;
            Effect::SetFastScroll(s.fast_scroll.with_level(d.fast_scroll.level()))
        }
        "letters_stay" => {
            differs(s.fast_scroll.letters_stay_ms == d.fast_scroll.letters_stay_ms)?;
            Effect::SetFastScroll(reborn_core::FastScroll {
                letters_stay_ms: d.fast_scroll.letters_stay_ms,
                ..s.fast_scroll
            })
        }
        "letters_album_views" => {
            differs(s.fast_scroll.album_views == d.fast_scroll.album_views)?;
            Effect::SetFastScroll(reborn_core::FastScroll {
                album_views: d.fast_scroll.album_views,
                ..s.fast_scroll
            })
        }
        "wheel_click" => {
            differs(s.wheel_click == d.wheel_click)?;
            Effect::SetWheelClick(d.wheel_click)
        }
        "choose:haptics" => {
            differs(s.haptics == d.haptics)?;
            Effect::SetHaptics(d.haptics)
        }
        "choose:wheel_haptics" => {
            differs(s.wheel_haptics == d.wheel_haptics)?;
            Effect::SetWheelHaptics(d.wheel_haptics)
        }
        "choose:wrap_around" => {
            differs(s.wrap_around == d.wrap_around)?;
            Effect::SetWrapAround(d.wrap_around)
        }
        "choose:artist_albums" => {
            differs(s.artist_albums == d.artist_albums)?;
            Effect::SetArtistAlbums(d.artist_albums)
        }
        "album_view" => {
            differs(s.album_view == d.album_view)?;
            Effect::SetAlbumView(d.album_view)
        }
        "album_order" => {
            differs(s.album_order == d.album_order)?;
            Effect::SetAlbumOrder(d.album_order)
        }
        "artists_list" => {
            differs(s.artists_list == d.artists_list)?;
            Effect::SetArtistsList(d.artists_list)
        }
        "audiobook_series" => {
            differs(s.audiobook_series == d.audiobook_series)?;
            Effect::SetAudiobookSeries(d.audiobook_series)
        }
        "genres_by_size" => {
            differs(s.genres_by_size == d.genres_by_size)?;
            Effect::SetBrowsing(reborn_core::BrowsingSwitch::GenresBySize, d.genres_by_size)
        }
        "sort_articles" => {
            differs(s.sort_articles == d.sort_articles)?;
            Effect::SetBrowsing(reborn_core::BrowsingSwitch::SortArticles, d.sort_articles)
        }
        "play_rows" => {
            differs(s.hide_play_rows == d.hide_play_rows)?;
            Effect::SetBrowsing(reborn_core::BrowsingSwitch::HidePlayRows, d.hide_play_rows)
        }
        "fm_radio" => {
            differs(s.fm_radio == d.fm_radio)?;
            Effect::Radio(reborn_core::RadioRequest::FmShow(d.fm_radio))
        }
        _ => return None,
    })
}

impl Ui {
    /// Hold Select on a settings row: a page of what it does, with Restore Default while the
    /// setting differs from how it came. `false`: the row has no such page.
    pub(crate) fn open_more(&mut self, m: &mut AppModel, label: &str, key: &str) -> bool {
        if !explained(m) {
            return false;
        }
        let Some(text) = more(key) else {
            return false;
        };
        self.more_about = Some(key.to_owned());
        Self::go(m, Screen::ValueDetail, format!("{label}\u{1f}{text}"));
        true
    }

    /// Holding Select on Error Reports' Install ID shows the ID large, to read it out or copy it
    /// into an issue without straining (Y2Linux #153).
    pub(crate) fn open_install_id(&mut self, m: &mut AppModel, key: &str, id: &str) -> bool {
        if key != INSTALL_ID_ROW || id.is_empty() {
            return false;
        }
        self.more_about = Some(INSTALL_ID.to_owned());
        Self::go(m, Screen::ValueDetail, format!("Install ID\u{1f}{id}"));
        true
    }

    /// Whether the open detail page is the large Install ID.
    pub(crate) fn showing_install_id(&self, m: &AppModel) -> bool {
        m.screen == Screen::ValueDetail && self.more_about.as_deref() == Some(INSTALL_ID)
    }

    /// The setting the open "more about" page explains, when it can still be restored.
    pub(crate) fn restorable(&self, m: &AppModel) -> Option<Effect> {
        if m.screen != Screen::ValueDetail {
            return None;
        }
        restore(m, self.more_about.as_deref()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::{self, Face};
    use reborn_core::{Action, CodecPreference};

    /// Every settings page with every row in focus, on a player with headphones, a name and
    /// codec choices: each row's line exists and fits.
    #[test]
    fn every_settings_row_is_explained() {
        let mut ui = Ui::default();
        ui.bluetooth.name = Some("Y2Linux".into());
        ui.bluetooth.codec_choices = vec![CodecPreference::Sbc, CodecPreference::Aac];
        let mut m = AppModel::default();
        m.platform.brightness_available = true;
        let pages: &[(Screen, &str)] = &[
            (Screen::Settings, ""),
            (Screen::SettingsAudio, ""),
            (Screen::SettingsPlayback, ""),
            (Screen::Output, ""),
            (Screen::SettingsDisplay, ""),
            (Screen::Battery, ""),
            (Screen::Customize, ""),
            (Screen::Customize, crate::customize::BROWSING),
            (Screen::Customize, crate::customize::SORTING),
            (Screen::Customize, crate::customize::SCROLLING),
            (Screen::Customize, crate::fast_scrolling::FAST_SCROLLING),
            (Screen::Customize, crate::customize::HAPTICS),
            (Screen::Customize, crate::buttons_page::BUTTONS),
            (Screen::SettingsLibrary, ""),
            (Screen::Update, ""),
            (Screen::Maintenance, ""),
            (Screen::About, ""),
            (Screen::Bluetooth, crate::pages::BT_CODECS),
        ];
        for &(screen, filter) in pages {
            m.screen = screen;
            m.navigation.filter = filter.into();
            m.navigation.focus = 0;
            let rows = crate::pages::page(&ui, &m, &[]).rows;
            assert!(!rows.is_empty(), "{screen:?} {filter}");
            assert!(
                rows.len() <= if screen == Screen::Settings { 9 } else { 6 },
                "{screen:?} {filter}: a page holds at most six rows"
            );
            for (focus, row) in rows.iter().enumerate() {
                m.navigation.focus = focus;
                let line = crate::pages::page(&ui, &m, &[])
                    .status
                    .unwrap_or_else(|| panic!("{screen:?} {filter}: {} has no line", row.label));
                if screen == Screen::Settings {
                    assert!(text::width(Face::R11, &line) <= 440., "one line: {line}");
                } else {
                    assert!(
                        text::wrap(Face::R11, &line, 420., 3).len() <= 2,
                        "two lines: {line}"
                    );
                }
            }
        }
    }

    /// The longer texts fit their page above its buttons.
    #[test]
    fn every_longer_text_fits_its_page() {
        for help in HELP {
            let Some(text) = more(help.key.trim_end_matches('*')) else {
                continue;
            };
            assert!(
                text::wrap(Face::R15, &text, 432., 9).len() <= 8,
                "{}: {text}",
                help.key
            );
            assert!(text.ends_with('.'), "{}", help.key);
        }
    }

    /// Hold Select on a setting: what it does and how it came; Restore Default while it differs.
    #[test]
    fn holding_select_explains_a_setting_and_restores_its_default() {
        let mut ui = Ui::default();
        let mut m = AppModel {
            screen: Screen::Customize,
            ..Default::default()
        };
        m.navigation.filter = crate::customize::SCROLLING.into();
        m.settings.smooth_scrolling = false;
        let rows = ui.rows(&m, &[]);
        m.navigation.focus = rows
            .iter()
            .position(|r| r.key == "smooth_scrolling")
            .unwrap();
        ui.action(&mut m, &[], Action::ContextMenu);
        assert_eq!(m.screen, Screen::ValueDetail);
        let (title, body) = m.navigation.filter.split_once('\u{1f}').unwrap();
        assert_eq!(title, "Smooth Scrolling");
        assert_eq!(crate::screens::screen_title(&m), "Scrolling");
        assert!(body.ends_with("Default: On."), "{body}");
        let keys: Vec<String> = ui.rows(&m, &[]).into_iter().map(|r| r.key).collect();
        assert_eq!(keys, ["more_restore", "back"]);
        m.navigation.focus = 0;
        assert_eq!(
            ui.action(&mut m, &[], Action::Select),
            Effect::SetSmoothScrolling(true)
        );
        assert_eq!(m.screen, Screen::Customize, "back on its page");
        assert_eq!(
            rows[m.navigation.focus].key, "smooth_scrolling",
            "on its row"
        );
        // As it came: only Back.
        m.settings.smooth_scrolling = true;
        ui.action(&mut m, &[], Action::ContextMenu);
        let keys: Vec<String> = ui.rows(&m, &[]).into_iter().map(|r| r.key).collect();
        assert_eq!(keys, ["back"]);
        // A place on the root has no page of its own words: hold does what it did.
        let mut m = AppModel {
            screen: Screen::Settings,
            ..Default::default()
        };
        ui.action(&mut m, &[], Action::ContextMenu);
        assert_eq!(m.screen, Screen::Settings);
    }
}
