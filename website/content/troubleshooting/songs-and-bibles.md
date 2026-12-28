---
description: "Fix song imports, deleted songs, missing verses and refused Bible chapters."
---

# Songs and Bibles

## A song file cannot be read

| Message | Why | What to do |
| --- | --- | --- |
| "this is not a song file Selah can read" | It is another program's own kind of file | Export it as text, OpenLyrics or SongSelect |
| "there are no words in it" | The file is empty, or has only chords | Check it in a text editor |
| "the file is damaged" | The XML inside is broken | Export it again |

A Word document is not plain text. Copy its words and use [Paste words](/guides/songs#paste-the-whole-song).

## A song came in with the wrong sections

Selah divides plain text at blank lines and at names such as "Verse 1" and "Chorus". Add these in the file and bring it in again, or open the song and correct it. See [Plain text that comes in well](/guides/import-songs#plain-text-that-comes-in-well).

To bring in a file again, first delete the song, because Selah skips songs it already has.

## I cannot press Show on a song

Save it first. Selah shows the saved words.

## I deleted a song by mistake

There is no undo. You can:

- Bring it in again from its file.
- [Restore a backup](/guides/backup#restore-a-backup) that has it. This replaces **everything** with the backup, so save a new backup first if you have changed other things.

If you use a shared folder, the song is deleted on the other computers too.

## A verse is not in this Bible

- **In a translation you added:** the verse was never put in. [Add it](/guides/add-a-translation), or choose another Bible.
- **In WEB or ASV:** newer translations leave out or move a few verses that the KJV has. Look in the KJV.
- **Check the number.** Some traditions number the Psalms differently.

## A pasted chapter is refused

Selah names the first problem it finds.

| Message | What to do |
| --- | --- |
| "Paste the verses first." | The box is empty. |
| It is not a list | Copy only the part from `[` to `]`, without any words around it. |
| "… has extra fields" | Keep only `book`, `chapter`, `verse` and `text`. |
| "The list mixes …" | Paste one chapter of one book at a time. |
| "… repeats verse …" | Remove the second one. |
| "… is longer than a verse" | Several verses are joined. Divide them. |

## The search finds nothing

- Type fewer words, or only part of one.
- For verses, use **Search words** on the Bible page and turn on **Look in every Bible installed**. The wording differs between versions.
- The song list on the **Songs** page searches titles and writers only. The search box on **Plan** and **Live** also looks in the words.
