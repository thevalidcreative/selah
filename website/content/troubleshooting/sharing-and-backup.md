---
description: "Fix shared folders that are not up to date, double songs and backups that cannot be restored."
---

# Sharing and backup

## The shared folder is not up to date

Settings, **Backup and sharing** shows **Not up to date** and a reason.

| Reason | What to do |
| --- | --- |
| "the shared folder cannot be reached right now" | Is the network drive connected, or the cloud program running? Can you open the folder yourself? |
| "the shared folder could not be read" | Check that your login may read the folder. |
| "the shared folder could not be written to" | Check that your login may change files there, and that there is free space. |

You can keep working. Selah tries again every 15 seconds and catches up.

## A song is missing on the other computer

1. Does each computer say **Up to date at** with a recent time?
2. Do both use the **same** folder, not two with the same name?
3. With Dropbox, OneDrive or Google Drive, has the cloud program finished on both? Set the folder to stay on the computer, not only online.
4. Is it a picture, a Bible or an imported presentation? [Those are not shared](/guides/several-computers#what-is-shared).

## A song appears twice

One of them ends in "(other version)".

**Why:** It was changed on two computers before they could compare. Selah kept both.

Compare them, copy over anything you need, and delete the one you do not want.

## A deleted song came back

If someone changed it on another computer at the same time, the change wins over the deletion. Delete it again.

## A backup cannot be restored

| Message | What to do |
| --- | --- |
| "that file is not a Selah backup" | Choose a file ending in `.selah`. |
| "that backup was made by a newer version of Selah — update Selah first" | Install the latest version, then restore. |
| "that backup file is damaged" | Copy it from its original place again, or use another backup. |

Selah checks the file first, so a failed restore changes nothing.

## I restored the wrong backup

Selah kept a copy of what you had. Restore the newest file starting with `before-restore` from the [`backups` folder](/settings/data-folder).

## After a restore, pictures are missing

Pictures, videos and imported slides are not in a backup. Copy the media folder to the same place as before and choose it on **Media**. Bring presentations in again.
