---
description: "Import songs from SongSelect, OpenLP, OpenSong, ChordPro and plain text files into Selah."
---

# Bring in song files

If your songs are already in another program, export them there and bring the files into Selah. You can choose many at once.

## Files Selah can read

| From | Kind of file |
| --- | --- |
| SongSelect (CCLI) | `.txt` and `.usr` |
| OpenLP and others | OpenLyrics (`.xml`) |
| OpenSong | its song files, which often have no ending |
| ChordPro | `.cho`, `.crd`, `.chopro`, `.chordpro`, `.pro` |
| Anything else | plain text |

Titles, writers, copyright, CCLI numbers, section names and the order are kept when the file has them. Chords are left out.

## Bring them in

1. Open **Songs**.
2. Press **Bring in song files**.
3. Choose one or more files.
4. Read the message that follows. It says how many songs came in, which were already in your library, and which could not be read.

Songs you already have are left alone, so bringing in the same folder twice is safe.

## From SongSelect

Selah cannot sign in to SongSelect or search it. Download the song on their website, then bring in the file. You need your own SongSelect account and licence.

## Plain text that comes in well

- The title on the first line, by itself.
- A blank line between sections.
- Optional names on their own line: `Verse 1`, `Chorus`, `Bridge`, `Pre-Chorus`, `Tag`, `Ending`, `Intro`.

```text
A Song of Morning

Verse 1
The first line of the verse
The second line of the verse

Chorus
The words everyone knows

Verse 2
Another verse begins here

Chorus
```

A repeated name with nothing under it, like the last `Chorus` above, means "sing it again". Without names, Selah calls the sections Verse 1, Verse 2 and so on.

## ProPresenter, EasyWorship and others

Selah does not open their own files. If the program can export to plain text, OpenLyrics or a SongSelect file, use that.

## If a file does not come in

See [A song file cannot be read](/troubleshooting/songs-and-bibles#a-song-file-cannot-be-read).
