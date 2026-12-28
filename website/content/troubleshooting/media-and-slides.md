---
description: "Fix videos that do not play, missing files, sound and PowerPoint or PDF imports."
---

# Media and slides

## A video will not play

**Why:** Video is played by parts of your computer's system, and it may not know this kind of video, even if the file is in the list.

1. Try the file in the video player that came with the computer.
2. Convert it to **MP4 with H.264 video and AAC sound**. The free program HandBrake can do this.
3. Put the new file in your media folder and press **Read again**.
4. **On Linux:** install the system's media plugins. On Ubuntu:

```bash
sudo apt install gstreamer1.0-libav gstreamer1.0-plugins-good gstreamer1.0-plugins-bad
```

Then open Selah again.

## There is no sound

1. Check the volume of the computer, and the output it uses. An HDMI cable often makes the projector the sound output.
2. Play the file in another program.
3. Is **Which screen** set to **None**? Selah plays sound through the congregation's screen, so without one it is silent.
4. **The screen** page on tablets and TVs never has sound.

## My files are not in the list

1. Press **Read again**.
2. Are they in folders inside the chosen one? Turn on **Include sub-folders**. Four levels are read.
3. Is the kind of file on the [list](/features/files-and-limits#files-selah-can-read)? Photos from an iPhone are often `.heic`, which Selah cannot show. Save them as JPG.
4. Did Selah say that it stopped early? One reading takes up to 2,000 files. Choose a smaller folder.

## A plan says a file has moved

The message is **a file in this has been moved or deleted**.

Put the file back under the same name and place, or remove the item and add the file again. If a USB drive is missing, connect it.

If the item is a PowerPoint or PDF from another computer, bring the original in again. Those slides stay on the computer where they were added.

## Only the words of a PowerPoint came in

**Why:** The computer has neither PowerPoint (on Windows) nor LibreOffice, so Selah could read only the words.

- Best: save the presentation as a PDF and bring that in.
- Or install LibreOffice, and bring the file in again.

## A presentation cannot be brought in

| Message | What to do |
| --- | --- |
| "this computer has no program that can open that file; save it as a PDF and choose that instead" | Do that, or install LibreOffice. |
| "this file could not be read; try saving it as a PDF" | The file may be damaged. Open it in PowerPoint and save it as a PDF. |
| "there are no words in that file…" | It has only pictures. Save it as a PDF. |
| "This PDF has a password. Save a copy without one and choose that." | Open it with the password and print or export a new PDF. |
| "This PDF could not be read." | Open it in a PDF reader and save or print it as a new PDF. |
| "This has … pages; Selah can bring in up to 400." | Divide it into parts. |

## Fonts look different in slides

LibreOffice uses another font if the right one is not installed. A PDF made on the original computer always looks right.
