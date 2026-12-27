<p align="center">
  <img src="assets/brand/png/app-icon-256.png" width="110" alt="">
</p>

<h1 align="center">Tributary</h1>

<p align="center">A free, open-source download manager for Windows, Linux and macOS.<br>
Fast downloads, videos, torrents and a browser extension. No ads, no account, no telemetry.</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#connect-your-browser">Connect your browser</a> ·
  <a href="#use-it">Use it</a> ·
  <a href="#if-something-doesnt-work">Help</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/app-dark.webp">
  <img src="docs/images/app-light.webp" alt="Tributary's download list, with one download split into 16 connections">
</picture>

## What it does

* **Faster downloads:** splits a file into up to 32 connections, and resumes after a crash or a
  lost connection.
* **Video and music** from the sites [yt-dlp](https://github.com/yt-dlp/yt-dlp) supports, with a
  choice of quality, MP3 and subtitles.
* **Torrents:** magnet links and `.torrent` files.
* **Browser extension** that hands downloads to Tributary in Chrome, Edge, Brave, Opera, Vivaldi
  and Firefox.
* **Order:** categories, queues, a scheduler, speed limits, download rules and a site grabber.
* **Sharing** files with devices on your network, compatible with [LocalSend](https://localsend.org/).

## Install

### With an installer

Go to the **[releases page](https://github.com/shivarya/tributary/releases)** and pick the file for
your system. If the page is empty, the first release isn't out yet:
[build it yourself](#build-it-yourself) until then.

| Your system | File to download |
|---|---|
| Windows 10 or 11 | `Tributary_<version>_x64-setup.exe` |
| Mac with an M-series chip | `Tributary_<version>_aarch64.dmg` |
| Mac with an Intel chip | `Tributary_<version>_x64.dmg` |
| Ubuntu, Debian, Mint | `Tributary_<version>_amd64.deb` |
| Fedora, openSUSE | `Tributary-<version>-1.x86_64.rpm` |
| Other Linux | `Tributary_<version>_amd64.AppImage` |

**Windows and macOS warn about Tributary** because it isn't signed with a paid certificate. Only
continue if you downloaded it from the releases page above; you can also
[check the file](SECURITY.md#verify-a-download) first.

* **Windows:** in the blue "Windows protected your PC" window, choose **More info**, then
  **Run anyway**. You don't need to be an administrator.
* **macOS:** drag Tributary to *Applications* and open it once. Then go to *System Settings* →
  *Privacy & Security* and click **Open Anyway**.

ARM Linux, a portable Windows version, updating and uninstalling are in the
[installation guide](docs/guide/installation.md).

### Build it yourself

On Windows you need [Git](https://git-scm.com/downloads), [Node.js 24](https://nodejs.org/),
[Rust](https://rustup.rs/) and the
[Visual Studio 2022 Build Tools](https://aka.ms/vs/17/release/vs_BuildTools.exe) with
*Desktop development with C++* ticked. Then open a new terminal and run these one at a time:

```powershell
git clone https://github.com/shivarya/tributary
cd tributary
npm ci --prefix app
npm ci --prefix extension
npm run build --prefix extension
cd app
npm run build:sidecar
npx tauri build --bundles nsis
```

It takes about 15 minutes and 3 GB of disk space, not counting those tools. The installer is then in
`target\release\bundle\nsis` in the `tributary` folder. For Linux and development see [BUILD.md](BUILD.md), for macOS
[docs/BUILD_MACOS.md](docs/BUILD_MACOS.md).

## Connect your browser

Tributary works without the extension, but with it, clicking a download in the browser opens
Tributary. The extension isn't in the browsers' stores, so you add it by hand once:

1. In Tributary, click the **gear** at the bottom left → **Browser integration** → your browser.
2. Click **Copy & open**, paste the address into the browser's address bar and press Enter.
3. Turn on **Developer mode** on that page.
4. Click **Load unpacked** and choose the folder Tributary shows (**Copy path** copies it).

The page in Tributary turns green when it's connected.

<img src="docs/images/connect-browser.webp" width="720" alt="Settings, Browser integration: the three steps to add the extension">

**Firefox** removes extensions added this way when it restarts. The
[extension guide](docs/guide/browser-extension.md) has the steps for Firefox and more help.

## Use it

| To download | Do this |
|---|---|
| **A file** | Click it in the browser, or copy its link and click **Add URL** in Tributary. |
| **A video or music** | Play it and click **Download video** on it, or paste the page's address into **Add URL**. Then choose the quality or MP3. |
| **A torrent** | Click a magnet link, open a `.torrent` file, or paste the magnet link into **Add URL**. |
| **Many files** | Right-click a page → **Download all links with Tributary**, or use the site grabber in the toolbar. |

Good to know:

* **Where files go:** your *Downloads* folder, sorted into folders such as *Video* and *Programs*.
  Change both in *Settings* → *Downloads*.
* **Let the browser download something itself:** hold **Alt** while you click.
* **Files that need you to be signed in:** turn on *Share site cookies with Tributary* in the
  extension's options. It's off because cookies give access to your accounts.
* **The first video can take a while to start:** Tributary first downloads yt-dlp and ffmpeg, the
  tools it uses for videos.
* **Closing the window** leaves Tributary running next to the clock, so downloads go on. To quit it,
  right-click its icon there.

### Privacy with torrents

Everyone who shares a torrent can see your IP address; that is how torrents work. To hide it, use a
VPN, or a SOCKS5 proxy: in *Settings* → *Proxy* → *SOCKS5*, add your proxy, turn on *Use it for
torrents too* and restart Tributary. With the proxy, peer search (DHT) and UDP trackers are off, so
some torrents find fewer peers or none.

## If something doesn't work

| Problem | Try this |
|---|---|
| The extension says **Not connected** | Start Tributary, then *Settings* → *Browser integration* → **Repair**, and restart the browser. |
| The browser still downloads files itself | Turn off other download managers' extensions, such as IDM's. Check that the file type is in *Settings* → *File types & capture*. |
| A download fails although it works in the browser | It probably needs you to be signed in: see *Share site cookies* above. |
| "The download link has expired" | Right-click the download → **Refresh download address…** and follow the steps. It goes on where it stopped. |
| A video doesn't download | Sites change often. Tributary updates yt-dlp by itself; try again a day later. |

More in the [extension guide](docs/guide/browser-extension.md#troubleshooting). Still stuck?
[Report a problem](https://github.com/shivarya/tributary/issues) with your Tributary version and
system. Report security problems [privately](SECURITY.md).

## More

* [Release notes](docs/RELEASE_NOTES.md)
* [AI agents and the command line](docs/guide/agents-and-command-line.md)
* [Contributing](CONTRIBUTING.md)

## Tributary and Prism

Tributary is an independent fork of [Prism](https://github.com/FortoGraphy/prism-download-manager)
by Jan Sechovec and contributors, based on Prism 1.4.4. It is not affiliated with or endorsed by the
Prism project; please report problems with Tributary here, not there. It adds download rules, groups
and column filters, saved proxy profiles, web seeds and uTP on Windows, and several security fixes;
the [release notes](docs/RELEASE_NOTES.md) list them all. Both apps can be installed side by side.

The crates keep their `prism-*` names so that changes from Prism merge easily;
[`scripts/rebrand.py`](scripts/rebrand.py) explains how.

## License

[MIT](LICENSE). Copyright (c) 2026 Jan Sechovec and Prism contributors, and Tributary contributors.
Other software in it: [THIRD_PARTY.md](THIRD_PARTY.md). Please download only what you have the right
to download.
