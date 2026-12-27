First start of Tributary
====================
Tributary isn't notarized by Apple (that needs a paid developer account), so macOS blocks it
the first time. Allow it once: in Terminal run

    xattr -dr com.apple.quarantine /Applications/Tributary.app

or open Tributary, then System Settings -> Privacy & Security -> "Open Anyway".

Tributary browser extension
=======================

Chrome, Edge, Brave, Opera, Vivaldi, Helium
1. Open chrome://extensions and turn on "Developer mode".
2. "Load unpacked" -> pick the folder Tributary shows in Settings -> Browser integration
   (~/Library/Application Support/Tributary/extension/chromium).
3. Pin the Tributary icon (puzzle icon -> pin). It should say "Connected".
   After a Tributary update, click the reload arrow next to Tributary on that page.

Firefox and Zen
1. Open about:debugging#/runtime/this-firefox
2. "Load Temporary Add-on..." -> pick manifest.json in the folder Tributary shows in
   Settings -> Browser integration (~/Library/Application Support/Tributary/extension/firefox).
   Firefox forgets temporary add-ons on restart.
