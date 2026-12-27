# Installing Tributary

Download the latest version from the **[releases page](https://github.com/shivarya/tributary/releases)**.
If the page is empty, the first release isn't out yet:
[build it yourself](../../README.md#build-it-yourself) until then.

| Your system | Download | Notes |
|---|---|---|
| Windows 10 / 11 (64-bit) | `Tributary_<version>_x64-setup.exe` | Recommended. Installs for your user account, no admin rights needed. |
| Windows (IT / all users) | `Tributary_<version>_x64_en-US.msi` | Installs for all users; needs administrator rights. |
| Windows (no install) | `Tributary-<version>-windows-x64-portable.zip` | Unzip anywhere (USB stick works). Settings stay next to `tributary.exe`. |
| macOS 11+ — Apple Silicon (M-series) | `Tributary_<version>_aarch64.dmg` | |
| macOS 11+ — Intel | `Tributary_<version>_x64.dmg` | |
| Ubuntu, Debian, Mint, Pop!_OS, elementary | `Tributary_<version>_amd64.deb` | ARM64: `Tributary_<version>_arm64.deb` |
| Fedora, openSUSE, RHEL | `Tributary-<version>-1.x86_64.rpm` | ARM64: `Tributary-<version>-1.aarch64.rpm` |
| Any other Linux | `Tributary_<version>_amd64.AppImage` | ARM64: `Tributary_<version>_aarch64.AppImage` |

Every release also contains `SHA256SUMS.txt`, and each file has a build provenance
attestation: see [Verify a download](../../SECURITY.md#verify-a-download).

The [browser extension](browser-extension.md) is optional. Install it if you want
Tributary to capture downloads and videos from your browser.

Launch at login is off for new profiles. You can enable it in Settings → General.

## Before opening the installer

[Verify the download](../../SECURITY.md#verify-a-download) or use the [verification script](verify-release.md). This checks where the build
came from. It cannot establish that the software is safe. If verification fails or
your antivirus flags a file, stop. Leave quarantined files in quarantine and report
the version, operating system and detection name without personal data.

---

## Windows

1. Run `Tributary_<version>_x64-setup.exe`.
2. Windows SmartScreen says "Windows protected your PC", because the installer isn't signed with
   a paid certificate. If you downloaded it from the releases page above, choose **More info**,
   then **Run anyway**. Otherwise, delete it.
3. Tributary starts and shows a short welcome tour. It sits in the system tray (bottom-right)
   while it works.

The installer also:
* registers Tributary with Chrome, Edge, Brave, Opera, Vivaldi, Chromium and Firefox (so the
  extension can talk to the app),
* opens `magnet:` links and `.torrent` files with Tributary,
* adds a Start-menu entry and an uninstaller (Settings → Apps → Tributary → Uninstall).

**Portable version:** unzip, run `tributary.exe`. Everything (settings, history, tools) stays in
the `data` folder next to it.

## macOS

1. Open the `.dmg` and drag **Tributary** into **Applications**.
2. Open it once. macOS blocks it, because Tributary is not notarized by Apple. If you downloaded it
   from the releases page above, go to **System Settings → Privacy & Security** and click
   **Open Anyway**. You don't need to turn off any protection.
3. Optional but recommended for video downloads: `brew install ffmpeg` (Tributary can also fetch a
   verified ffmpeg build by itself — Settings → Video & streams → Check tools).

## Linux

**Debian / Ubuntu family**

```bash
sudo apt install ./Tributary_<version>_amd64.deb
```

**Fedora / openSUSE**

```bash
sudo dnf install ./Tributary-<version>-1.x86_64.rpm      # openSUSE: sudo zypper install ./Tributary-*.rpm
```

The package needs any `ffmpeg` (`/usr/bin/ffmpeg`): Fedora's `ffmpeg-free` or the full
`ffmpeg` from RPM Fusion both work, and Tributary uses whichever is installed.

**AppImage (any distribution)**

```bash
chmod +x Tributary_<version>_amd64.AppImage
./Tributary_<version>_amd64.AppImage
```

The deb/rpm packages register Tributary with Chrome, Chromium, Edge and Firefox for all users;
the app itself also registers Brave, Vivaldi and Opera for your user on every start.
`ffmpeg` is installed as a dependency of the deb/rpm packages (AppImage users: install
`ffmpeg` from your distribution for video features).

The tray icon needs an AppIndicator-capable desktop (KDE, Cinnamon, XFCE, MATE work out of the
box; on GNOME install the *AppIndicator and KStatusNotifierItem Support* extension).

## Updating

Install the newer version over the old one — your downloads, queues and settings are kept.
yt-dlp (used for video sites) updates itself automatically in the background.

## Uninstalling

* **Windows:** Settings → Apps → Tributary → Uninstall (removes the browser registration too).
  Settings and the download list stay in `%APPDATA%\Tributary`; delete that folder to remove them.
  Your downloaded files are never touched.
* **macOS:** drag Tributary from Applications to the Trash. Settings live in
  `~/Library/Application Support/Tributary` if you want to remove them as well.
* **Linux:** `sudo apt remove tributary` / `sudo dnf remove tributary`; settings live in
  `~/.local/share/tributary`.
