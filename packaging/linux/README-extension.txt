Tributary browser extension
===========================

  Chrome / Edge / Brave / Opera / Vivaldi / Helium / Chromium
    Settings -> Browser integration in Tributary shows the folder to add and the steps:
    chrome://extensions -> turn on "Developer mode" -> "Load unpacked" -> the `chromium` folder.
    After a Tributary update, click the reload arrow next to Tributary there.

  Firefox / Zen
    about:debugging#/runtime/this-firefox -> "Load Temporary Add-on" -> manifest.json
    in the `firefox` folder Tributary shows in Settings -> Browser integration:

      deb / rpm   /usr/lib/Tributary/extension
      AppImage    ~/.local/share/tributary/extension (Tributary copies it there: the AppImage's own
                  files move to a new place every time it starts)

    or tributary-firefox.zip from the release page, unzipped into a folder that stays.

Tributary registers its native messaging host automatically. Open Tributary -> Settings ->
Browser integration to check the status or repair it with one click.
