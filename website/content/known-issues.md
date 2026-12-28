---
description: "Known bugs and limitations in Selah 0.4.0, with a way around each."
---

# Known issues

What we know does not work, or not fully, in **Selah 0.4.0**, with a way around it where there is one.

## Bugs

### Fix-Windows.bat does not find the installer

The helper looks for a file called `Selah-Setup-….exe`, but the installer's name ends in `x64-setup.exe`. It then says it could not find it.

**Instead:** open the installer yourself and choose **More info**, **Run anyway**.

### Follow the Live screen does nothing

This switch in **Settings**, **Screen** is saved, but nothing changes when you turn it off. The screen always follows Live.

**Instead:** press **Turn screen off** if you do not want to show anything.

### Some texts say no Bible is included

The welcome screen, the Add a Translation tab and the Bible text tab contain lines saying that Selah has no Bible text of its own, or that you can add a file. WEB, KJV and ASV **are** included, and there is no button for adding a Bible file. Bibles are added on [the Bible page](/guides/add-a-translation).

### The welcome screen is not centred

In a wide window, the first welcome screen sits to the left. It works as it should.

## Limitations

### Computers and installing

- **Security warnings.** The installers are not signed, so Windows and Mac warn you. See [Install Selah](/getting-started/install).
- **No automatic updates.** You download new versions yourself.
- **Older Linux.** Systems older than Ubuntu 22.04 are not supported.

### Listening

- English only.
- It does not know who is speaking, and does not work well through music.
- Quotes are found only if the wording is close to a Bible you have installed.

### Songs and Bibles

- Deleting a song happens at once and cannot be undone. Keep [backups](/guides/backup).
- Chords are not shown.
- There is no direct search in SongSelect.
- Bibles under copyright cannot be downloaded in Selah.

### Media and slides

- Whether a video plays depends on the computer. MP4 with H.264 and AAC is safest.
- Animations and videos inside a presentation do not come in.
- With **Which screen** set to **None**, videos and sound files are silent.
- **The screen** page for tablets and TVs has no sound.

### Screens

- Screens are remembered by number. Check Settings after changing cables.

### Sharing and backup

- A shared folder has songs and plans only.
- A backup does not contain pictures, videos or imported slides.

## Compatibility

Every release is built, installed and opened automatically on Windows, Mac and Ubuntu before it is published. Phones, OBS, vMix, Stream Deck, MIDI and cloud folders were checked with simulated devices, but not yet with every real one. Try your own equipment before a service, and [tell us](/support) what you find.

## What Selah does not do

- Connect to Planning Center
- Send NDI by itself
- Blend several projectors into one picture, or drive a video wall
- Control lights
- Edit video, or sell pictures and videos
- Record or stream the service

## Report something new

See [Get help](/support).
