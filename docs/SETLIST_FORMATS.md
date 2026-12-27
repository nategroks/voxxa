# Song files voxxa can read

Song files are the files you bring, with the words of your songs. Press
"Change today's songs" ("Choose today's songs" while there are none), then
"Choose files", or drop the files there: one or many, of different kinds.
voxxa makes one set out of them, and keeps every set you load under "Recent
setlists". That list holds about 4.5 million letters: years of Sundays, or
one very large song library. When it is full, a new set still goes in and
voxxa says that it is not in the list. Export keeps such a set as a file.

A framework file is something else, and it is coming: voxxa will build it
by itself after it has listened to a set. It will hold the order sung, the
repeats and the timings, and the title and the words of the songs too. It
stays on this PC; keep it as private as the songs. The app does not make
one yet. More: [framework files](framework-files.md).

The words in the samples below, and in `examples/`, belong to no song: a script
draws them by a rule (`scripts/fixtures/made_up_songs.py`).

| Extension | Format | One file = |
|---|---|---|
| `.json` | voxxa's own song file | A whole set |
| `.voxxa-set` | What the Export link saves | A whole set |
| `.txt` | Plain text | One song |
| `.openlyrics` / `.xml` | OpenLyrics XML | One song |
| `.xml` | OpenSong XML | One song (detected by root element) |
| `.cho` / `.chordpro` / `.pro` | ChordPro | One song |
| `.pptx` | PowerPoint | One song |
| `.pdf` | PDF | One song (one slide per page) |
| `.pro` / `.pro7` | ProPresenter 7 file | One song |
| `.db` | EasyWorship 6 SQLite library | Many songs |

You can load many files with one song each in one go. A file that holds a
whole set, or many songs, must come by itself: load it alone.

You can also bring in a whole service plan from **Planning Center
Services**: Advanced mode > Slides > "Or import from Planning Center".
It asks for the Application ID and the Secret of a personal access token.
A song without words in Planning Center stays out of the set, and voxxa
names it: write its words there, then import the plan again. A line that is
only a section's name, such as `Verse 1` or `Chorus:`, is a label there as
it is in a [plain text](#plain-text) file.

## The same slides in voxxa and in your app

With FreeShow, voxxa takes the slides from the show that has the song's
title, so there is nothing to compare.

With every other app, voxxa counts. Each song needs the same slides, in the
same order, in voxxa and in the app. One slide more on one side, and from
there on the wrong slide goes up. So leave no title slide and no blank slide
that only one of them has. Count the slides of each song in both, then step
through each song once.

WorshipTools Presenter opens each song on a blank slide of its own. That one
is right: voxxa counts it, so do not add it to your song file.

---

## Native JSON

The simplest format. Drop a `.json` file shaped like this:

```json
{
  "setlist": [
    {
      "title": "Song C with a Chorus",
      "slides": [
        { "id": 0, "text": "Abisa ukudo omiyo ove ronabubo azeq" },
        { "id": 1, "text": "Volufuv upeyajo ove sejepubeg" },
        { "id": 2, "text": "Ivadogob ekagaputi urunad fulamu" }
      ]
    }
  ]
}
```

Slide IDs are re-numbered on load; you can leave them as `0` or omit
them entirely (in the JS path they get reassigned).

**Optional section labels.** A song may say which slides are a
verse, a chorus, a bridge or a tag, so the conductor expects a repeated
chorus and returns to the right verse after it:

```json
"sections": [
  { "kind": "verse", "slides": [0] },
  { "kind": "chorus", "slides": [1] },
  { "kind": "verse", "slides": [2] }
]
```

`slides` are 0-based indices within the song, in ascending order; a slide
may be in at most one section, and unlabelled slides are fine. `kind` is
`verse`, `chorus` (`refrain` means the same), `bridge` or `tag`; any other
word is read as `other`. Setlists without `sections` load exactly as before.

## `.voxxa-set` envelope

Exported via the **Export** link in the song-title row. Same JSON as
the native format with an envelope:

```json
{
  "voxxa_set_version": 1,
  "exported_at": "2026-05-28T10:30:00Z",
  "setlist": [ ... ]
}
```

The version field exists so future format changes can be detected. For
now version 1 is "literally the native JSON wrapped".

## Plain text

```
Song A

Iguronu ovivareko fivase, jax mimeguyu eseku gefebite
Ulukodu mifatot omojopog yoyuti nidedole apodu ixe

Akoyi belileno ketez uza, bidir ugayavise ove jave
Mavivez ziz jax ove duzisulan uza, tigaf odapobub
```

Rules voxxa applies:

- The first block of one line is the song title, unless it is a section
  label. Without one the file name (minus extension) is used.
- Blank lines separate slides.
- A line containing only `---` or `===` is an explicit slide break.
- A leading section label (`Verse 1`, `Chorus`, `Bridge`, `Pre-Chorus`,
  `Tag`, `Outro`, `Intro`, `Refrain`, `Ending`, `Interlude`, with or
  without a number and a colon) is **left out** of the slide. It is a
  note for you, and nobody sings it.

## OpenLyrics XML

The format used by OpenLP. Each `<verse>` becomes one slide.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<song xmlns="http://openlyrics.info/namespace/2009/song" version="0.8">
  <properties>
    <titles><title>Song A</title></titles>
  </properties>
  <lyrics>
    <verse name="v1">
      <lines>Iguronu ovivareko fivase, jax mimeguyu eseku gefebite<br/>Ulukodu mifatot omojopog yoyuti nidedole apodu ixe</lines>
    </verse>
  </lyrics>
</song>
```

Notes:

- `<br/>` inside `<lines>` becomes a newline.
- Multi-part verses (`<lines part="men">`) are concatenated into one
  slide. If you want separate slides per part, use separate `<verse>`
  elements.

## OpenSong XML

OpenSong stores lyrics as a single `<lyrics>` blob with inline section
markers, without tags for each section.

```xml
<song>
  <title>Song A</title>
  <lyrics>[V1]
Iguronu ovivareko fivase, jax mimeguyu eseku gefebite
Ulukodu mifatot omojopog yoyuti nidedole apodu ixe

[C]
Uqu uza volufuv upeyajo ove sejepubeg</lyrics>
</song>
```

Rules voxxa applies:

- `[V1]`, `[C]`, `[B]`, `[T]` and other short markers in brackets start
  a new slide.
- Lines starting with `.` are chord rows. voxxa skips them.
- Lines starting with `;` are comments. voxxa skips them.
- Blank lines within a section break into a new slide.

## ChordPro

A common chord-chart format used by SongSelect downloads, OnSong,
Chordify, and many other tools.

```
{title: Song A}
{artist: Traditional}

[G]Iguronu ovivareko fivase, [C]jax mimeguyu eseku gefebite
[D]Ulukodu mifatot omojopog [G]yoyuti nidedole apodu ixe

{start_of_chorus}
[C]Uqu uza volufuv upeyajo [D]ove sejepubeg
{end_of_chorus}
```

Rules voxxa applies:

- `{title: ...}` or `{t: ...}` → song title.
- `{start_of_*}` (`soc`, `sov`, `sob`, `sot`) and matching `{end_of_*}` →
  start / end a slide.
- All other `{directive}` lines (comments, key, tempo, artist…) are
  ignored.
- Inline `[Chord]` markers are stripped from lyric output.
- Blank lines break into slides.

## .pptx (PowerPoint)

Each PowerPoint slide becomes one voxxa slide. voxxa pulls text from
the `<a:t>` elements inside `ppt/slides/slide{N}.xml`. A slide without text
(only a picture, for example) stays in the set as an empty slide, so the
count is the one of your deck. voxxa never moves to it by itself.

Tips:

- Make sure your lyrics are real text boxes, not images of lyrics.
  voxxa can't OCR.
- Two or three lines per slide work best. A slide may have more: voxxa
  follows it too.

## PDF

One PDF page becomes one voxxa slide. Text is extracted page-by-page
via `pdf-extract` (which handles ToUnicode mappings and Identity-H
encoded PDFs correctly).

Limitations:

- Scanned / image-only PDFs (bulletin scans) extract no text. voxxa
  shows an error in that case. It cannot read words in a picture.
- Two-column lyric sheets read left-to-right line-by-line, which is
  usually wrong. Single-column Worship-Together-style lyric PDFs are
  the happy path.

## ProPresenter 7 (`.pro`, `.pro7`)

ProPresenter's native format. voxxa takes **the lyrics only** and leaves
themes, fonts, media references and stage display layouts out.

ChordPro files can end in `.pro` too: voxxa looks inside the file and knows
which of the two it is.

Each RTF blob inside the protobuf becomes one slide. ProPresenter often
keeps the same text twice in a row, for the audience and for the stage
display. Two slides in a row with the same words become one, so if your
song has that, voxxa has one slide fewer. Blocks shorter than 3 characters
are dropped, since they are usually theme labels or footer fields. Compare
the count with ProPresenter's.

## EasyWorship 6 (`.db`)

The whole EW6 song library in a single file. voxxa loads **every song**
in it, and this version has no way to take a song off the list again.
For a Sunday, bring the day's songs as separate files instead.

voxxa probes for the song table (`song` / `songs` / `tblSongs`), the
lyric column (`words` / `lyrics` / `song_words` / `song_text` /
`content`), and the title column (`title` / `song_title` / `name`).
Lyrics stored as RTF are stripped to plain text.

**EasyWorship 7 is not supported**, because it switched from SQLite to
Firebird. We have not tried an export from it either. For EasyWorship 7, and
for any other program without an export that voxxa reads, a plain `.txt` file
for each song works: see [Plain text](#plain-text).

---

## Authoring tips

voxxa compares the words it hears with the words of each slide. To help
it:

1. **Keep slides short.** Two or three lines per slide work best. A
   longer slide works too, but a whole song on one slide leaves voxxa
   nothing to move to.
2. **Match the slides to what's actually being sung.** If your bridge
   has a different lyric on the second pass, that should be a separate
   slide; otherwise the conductor will think you're still on the first.
3. **Don't put titles on lyric slides.** "Song A" is the song
   title, not lyric text. The first non-label line in a `.txt` file
   becomes the title automatically.
4. **Don't include chord annotations.** voxxa strips `[G]` from
   ChordPro and `.` chord rows from OpenSong, but mixed-in chord
   names in plain text will confuse matching.

If a song misfires, the inline slide editor (double-click a slide card)
lets you tune the text on the fly. Edits apply immediately to the
conductor without restarting.
