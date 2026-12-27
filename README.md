<p align="center">
  <img src="assets/brand/png/app-icon-256.png" width="120" alt="Tributary">
</p>

<h1 align="center">Tributary</h1>

<p align="center">A fast, open-source download manager for Windows, Linux and macOS,<br>
with browser integration, video downloads and torrents.</p>

Tributary is an independent fork of [Prism](https://github.com/FortoGraphy/prism-download-manager)
by Jan Sechovec and contributors, based on Prism 1.4.4. It is not affiliated with or endorsed by
the Prism project; please report problems with Tributary here, not there.

It splits a download into up to 32 connections, resumes after a crash or a lost connection, and
takes over downloads from your browser. No ads, no account, no telemetry.

## What it does

* **Downloads**: HTTP(S), FTP/FTPS, HLS and DASH streams, BitTorrent and magnet links; queues, a
  scheduler, speed limits, categories, batch downloads and a site grabber.
* **Video and music** from the sites [yt-dlp](https://github.com/yt-dlp/yt-dlp) supports, with
  quality choice, subtitles, chapters and SponsorBlock.
* **Browser extension** for Chrome, Edge, Brave, Opera, Vivaldi and Firefox.
* **Tributary Send**: files and text to devices on the same network, compatible with
  [LocalSend](https://localsend.org/) and Prism Send.
* **Agents and scripts**: an MCP server and a command line, off until you turn them on
  ([guide](docs/guide/agents-and-command-line.md)).

## What differs from Prism 1.4.4

See the [release notes](docs/RELEASE_NOTES.md) for the whole list. In short: download rules,
groups and column filters in the list, saved proxy profiles, web seeds for torrents and separate
audio in HLS streams, plus security hardening:

* names that disguise a file's type with invisible characters are cleaned;
* a settings file from someone else can't redirect files, traffic or tokens, trust a device or
  switch protection off, and exported settings no longer contain passwords or tokens;
* the server that receives files limits connections and their waiting time;
* torrent web seeds don't bypass the proxy; dependencies with known vulnerabilities are updated;
* sharing cookies from the browser is off until you turn it on.

## Install

Build it from source for now ([BUILD.md](BUILD.md)); installers will be on the
[releases page](https://github.com/shivarya/tributary/releases). They are not signed with a paid
certificate, so Windows SmartScreen warns about them.

```bash
git clone https://github.com/shivarya/tributary
cd tributary
npm ci --prefix app && npm ci --prefix extension
npm run build --prefix extension
cd app && npm run tauri:build
```

The extension isn't in the browsers' stores. Tributary shows how to add it on the first start and
in *Settings* → *Browser integration*; details are in the
[extension guide](docs/guide/browser-extension.md). It can be installed next to Prism: it has its
own data folder, extension and browser helper.

## Taking in changes from Prism

The crates keep their `prism-*` names so upstream changes merge easily.
[`scripts/rebrand.py`](scripts/rebrand.py) explains how.

## License

[MIT](LICENSE). Copyright (c) 2026 Jan Sechovec and Prism contributors, and Tributary contributors.
Third-party components: [THIRD_PARTY.md](THIRD_PARTY.md). Please download only what you have the
right to download.
