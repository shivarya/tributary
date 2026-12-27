# Installing the Tributary browser extension

The extension is what makes Tributary feel like magic in the browser:

* clicking a download link opens Tributary's **Download File** window instead of the browser's
  download bar (hold **Alt** while clicking to let the browser handle it),
* a **Download video** button appears over video players — choose **MP4 + quality** or
  **MP3**,
* right-click menu: *Download with Tributary*, *Download all links / images / videos*,
* the toolbar popup lists every video and audio stream found on the page, one row per stream
  with its qualities to pick from; it follows the page as you move around a site, and **Clear**
  empties it.

> The Tributary **app must be installed first** — the extension talks to it through a small
> helper that the installer registers. Tributary → **Settings → Browser integration** shows the
> status of every browser and repairs it with one click.

> **Easiest way:** Tributary guides you through this on first start, and any time from
> **Settings → Browser integration**. It turns green when the extension connects.

Tributary's extension isn't in the browsers' stores, so it is added by hand.

## Chrome, Edge, Brave, Opera, Vivaldi, Helium

1. Open the browser's extensions page: `chrome://extensions` (`edge://extensions`,
   `brave://extensions`, …).
2. Turn on **Developer mode**.
3. Click **Load unpacked** and pick the folder that Tributary → **Settings → Browser
   integration** shows. Tributary keeps the files in it up to date.
4. Pin the Tributary icon: click the puzzle icon in the toolbar → pin **Tributary**. Click it: it
   should say **Connected**.

After a Tributary update, click ↻ next to Tributary on the extensions page. Without the app's
folder, unzip `tributary-chromium.zip` from the
[latest release](https://github.com/shivarya/tributary/releases/latest) into a folder that stays.

## Firefox, Zen and Waterfox

Firefox 140 or later. Firefox keeps an extension added by hand only until it restarts, unless it is a Developer
Edition, Nightly or ESR:

* **Try it now (until restart):** open **`about:debugging#/runtime/this-firefox`** →
  **Load Temporary Add-on…** → pick `manifest.json` inside the **`firefox`** folder. Tributary →
  Settings → Browser integration shows the folder (it's also in `tributary-firefox.zip` on the
  [latest release](https://github.com/shivarya/tributary/releases/latest)).
* **Permanent (Firefox Developer Edition / Nightly / ESR):** open `about:config`, set
  `xpinstall.signatures.required` to `false`, then open `about:addons` → gear icon →
  **Install Add-on From File…** → pick `tributary-firefox.zip`.

## Already using IDM or another download manager?

Their browser extensions compete for the same downloads. Disable (or remove) the
*IDM Integration Module* or similar extensions in `chrome://extensions`, otherwise they may
grab downloads before Tributary sees them.

## Troubleshooting

| Symptom | Fix |
|---|---|
| Popup says **Not connected** / *Tributary isn't reachable* | Start Tributary (it lives in the tray), then click **Retry** in the popup. Still failing → Tributary → Settings → Browser integration → **Repair**, then restart the browser. |
| *Failed to start native messaging host* (Windows) while Tributary runs and Browser integration is green | The browser couldn't start Tributary's helper. Update Tributary: since 1.2.6 the helper no longer needs the Visual C++ Redistributable. Still failing → Windows lacks the `ComSpec` variable, which Chrome needs to start any helper: run `setx ComSpec "%SystemRoot%\system32\cmd.exe"` in a terminal, then quit the browser completely and start it again. Chrome started with `--enable-logging --v=1` writes the reason to its log (search for `launch_context_win`). |
| Downloads still go to the browser | Make sure *Capture downloads* is on in the popup; check the file type is in Settings → File types (e.g. images are not captured by default); `blob:` downloads (some web apps) can't be handed over. |
| No **Download video** button | Hover the video; check *Show video button* in the extension options; reload the page after installing. |
| "Extension ID" mismatch in Browser integration | You loaded a modified copy. Load the folder Tributary shows; its ID is `aaofnbphacmpkokjnmdmkodggbgnibnp`. |
| Linux Flatpak/Snap browsers | Flatpak browsers can't run native helpers (browser limitation). Snap Firefox asks for permission once. Use a deb/rpm browser for full integration. |

## Privacy

The extension passes download addresses, page information and the browser user agent
to the local Tributary app through native messaging. Addresses may contain private tokens.

**Share site cookies with Tributary** is off by default, including after an upgrade.
To use it, open the extension options, enable the switch and save. This allows session
cookies for automatic captures, redirects, manual downloads and video menus. Some
downloads that require sign-in may fail without it. Turn it off and save to stop sharing
on subsequent requests. Previously transferred data is not erased.

This preference is local to the extension. It does not change the browser permissions
requested by the extension or the desktop app's separate video cookie settings.
