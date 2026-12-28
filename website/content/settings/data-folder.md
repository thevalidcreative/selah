---
description: "Where Selah stores its library, logs and safety copies on Windows, Mac and Linux."
---

# Where Selah keeps its files

You never need to open this folder in normal use. It helps when you want a log, or a safety copy made before a restore.

## Where it is

| System | Folder |
| --- | --- |
| Windows | `%APPDATA%\app.selah.desktop` |
| Mac | `~/Library/Application Support/app.selah.desktop` |
| Linux | `~/.local/share/app.selah.desktop` |

**To open it on Windows:** press <kbd>Windows</kbd> <kbd>R</kbd>, paste the path and press Enter.

**To open it on a Mac:** in Finder, choose **Go**, **Go to Folder**, and paste the path.

## What is inside

| Folder | What it holds |
| --- | --- |
| `database` | Your library in one file: songs, plans, Bibles and settings |
| `media/slides` | Pictures of the pages from PowerPoint and PDF files |
| `backups` | A copy of your library from before each restore |
| `logs` | One log for each day, named `selah.log` with the date |
| `models` | Empty, unless you put a voice model there |

Your pictures and videos are not here. They stay in the folder you chose.

::: danger Do not change the database
Do not edit, move or sync the `database` folder, and do not copy it while Selah is open. Use [Save a backup](/guides/backup) to copy your library, and a [shared folder](/guides/several-computers) to use it on several computers.
:::
