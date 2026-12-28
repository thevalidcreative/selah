---
description: "Download and install Selah on Windows, Mac or Linux, step by step, including the security warnings."
---

# Install Selah

Selah runs on Windows, Mac and Linux. Download the file for your computer from the **[latest release on GitHub](https://github.com/thevalidcreative/selah/releases/latest)**. The files are listed there under **Assets**.

| Your computer | File to download |
| --- | --- |
| Windows | the one ending in `x64-setup.exe` |
| Windows, installed by an IT team | the one ending in `.msi` |
| Mac with an Apple chip (M1 or newer) | the one ending in `aarch64.dmg` |
| Mac with an Intel chip | the one ending in `x64.dmg` |
| Ubuntu, Debian or Mint | the one ending in `amd64.deb` |
| Other Linux | the one ending in `amd64.AppImage` |

::: tip Which chip does my Mac have?
Open the Apple menu and choose **About This Mac**. "Chip: Apple M…" means an Apple chip. "Processor: Intel" means an Intel chip.
:::

Your computer may warn you while installing, because Selah is not yet signed with a paid certificate from Microsoft or Apple. The steps below take you past that. Only do this with files you downloaded from the link above.

## Windows

1. Open the file ending in `x64-setup.exe`.
2. If a blue box says **Windows protected your PC**, click **More info**, then **Run anyway**.
3. Follow the installer. Selah is then in your Start menu.

Selah uses a Microsoft part called WebView2 to draw its windows. Most computers have it already. If yours does not, the installer fetches it, which needs the internet that one time.

## Mac

1. Open the `.dmg` file.
2. Drag **Selah** into **Applications**.
3. Open **Terminal** (press <kbd>Cmd</kbd> <kbd>Space</kbd> and type "Terminal").
4. Paste this line and press Return. It asks for your Mac password, which stays hidden as you type.

```bash
sudo xattr -cr /Applications/Selah.app
```

5. Open Selah from Applications.

The line removes the "downloaded from the internet" mark that makes a Mac refuse apps without an Apple certificate. If you skip it, the Mac may say [Selah is damaged](/troubleshooting/install#mac-says-selah-is-damaged). It is not.

If you prefer not to type it, download `Fix-macOS.command` from the same page and open it after dragging Selah into Applications. It does the same thing.

## Linux

For Ubuntu, Debian or Mint, open a terminal in the folder with the download:

```bash
sudo apt install ./Selah_*_amd64.deb
```

For other systems, use the AppImage. Make it runnable once, then open it:

```bash
chmod +x Selah_*_amd64.AppImage
```

```bash
./Selah_*_amd64.AppImage
```

The Linux files are built on Ubuntu 22.04, so use a system of that age or newer.

## Update to a newer version

Selah does not update itself. To update:

1. [Save a backup](/guides/backup).
2. Close Selah.
3. Download the new version and install it the same way, over the old one.

Your songs, plans, Bibles and settings are kept in a [separate folder](/settings/data-folder), so installing a new version does not touch them.

::: warning Not on a Sunday morning
Update during the week, then open last week's plan and step through it before you rely on the new version.
:::

## Next

[Set up in three choices](/getting-started/first-setup).
