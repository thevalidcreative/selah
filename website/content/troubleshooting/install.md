---
description: "Fix problems installing or opening Selah on Windows, Mac and Linux."
---

# Installing and opening

## Windows protected your PC

**Why:** Selah has no paid certificate from Microsoft yet, so Windows does not know it.

1. Click **More info**.
2. Click **Run anyway**.

If there is no **Run anyway**, your organisation may block unknown apps. Ask whoever looks after the computer.

## Fix-Windows.bat could not find the installer

**Why:** The helper looks for the installer beside itself. The helper from version 0.4.0 also looks for the wrong file name.

1. Download `Fix-Windows.bat` and the file ending in `x64-setup.exe` from the [latest release](https://github.com/thevalidcreative/selah/releases/latest).
2. Put both in the same folder and open `Fix-Windows.bat` again.

You can also do without it. Open the file ending in `x64-setup.exe` yourself, then choose **More info** and **Run anyway**.

## Mac says Selah is damaged

The message is **"Selah" is damaged and can't be opened**, or that Apple cannot check it.

**Why:** Macs refuse downloaded apps that have no Apple certificate. The app is not damaged.

1. Make sure Selah is in **Applications**.
2. Open **Terminal**.
3. Paste this line and press Return, then type your Mac password. It stays hidden as you type.

```bash
sudo xattr -cr /Applications/Selah.app
```

4. Open Selah again.

You may need to do this again after installing a new version.

## The Mac app does not start on an Intel Mac

**Why:** You have the file for Apple chips. Download the one ending in `x64.dmg`.

## The AppImage does not open

1. Make it runnable:

```bash
chmod +x Selah_*_amd64.AppImage
```

2. If it still does not open, start it this way, which does not need FUSE:

```bash
./Selah_*_amd64.AppImage --appimage-extract-and-run
```

3. If it speaks of `GLIBC`, your system is older than Ubuntu 22.04. Use a newer one.

On Ubuntu, Debian and Mint, the `.deb` file is easier.

## The window is empty or does not appear

1. Close Selah completely and open it again.
2. Restart the computer.
3. **On Windows:** Selah needs Microsoft's WebView2. Connect to the internet and run the Selah installer again; it adds WebView2 if it is missing.
4. Install the latest version of Selah over the old one. Your library stays.
5. Still empty? [Get help](/support), with the newest file from the [`logs` folder](/settings/data-folder).
