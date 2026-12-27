; Tributary NSIS installer hooks (included by Tauri's NSIS template).
; Registers the browser native messaging host and the magnet: link handler for the
; current user, and removes them again on uninstall.

; Show the install log on the progress page instead of hiding it behind "Show details".
ShowInstDetails show

; The browser keeps the native messaging host running while the extension is connected, which
; locks tributary-native-host.exe. Stop it before files are replaced or removed; the extension
; reconnects on its own afterwards. Copies moved aside by an earlier update (see below) go too.
!macro TRIBUTARY_STOP_HOST
  DetailPrint "Stopping the browser helper..."
  ; Without its output: when no browser runs it, "process not found" looked like a failed
  ; installation in the log (#458).
  nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM tributary-native-host.exe'
  Pop $R9
  Sleep 300
  Delete "$INSTDIR\tributary-native-host.old*.exe"
!macroend

; The extension starts the host again with its next message, often before the installer gets
; to the file, and writing it then fails ("Error opening file for writing"). Windows lets a
; running program be renamed, so a host that is still there is moved aside and the new one is
; written under its name. The moved copy is deleted by the next update or uninstall.
!macro TRIBUTARY_FREE_HOST_FILE
  ClearErrors
  Delete "$INSTDIR\tributary-native-host.exe"
  ${If} ${Errors}
    StrCpy $R9 0
    ${Do}
      IntOp $R9 $R9 + 1
    ${LoopWhile} ${FileExists} "$INSTDIR\tributary-native-host.old$R9.exe"
    DetailPrint "The browser helper is in use; moving it aside."
    Rename "$INSTDIR\tributary-native-host.exe" "$INSTDIR\tributary-native-host.old$R9.exe"
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro TRIBUTARY_STOP_HOST
  !insertmacro TRIBUTARY_FREE_HOST_FILE
!macroend

!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Registering browser integration..."
  nsExec::ExecToLog '"$INSTDIR\tributary-native-host.exe" register'
  WriteRegStr HKCU "Software\Classes\magnet" "" "URL:Magnet link"
  WriteRegStr HKCU "Software\Classes\magnet" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\magnet\DefaultIcon" "" "$INSTDIR\tributary.exe,0"
  WriteRegStr HKCU "Software\Classes\magnet\shell\open\command" "" '"$INSTDIR\tributary.exe" "%1"'
  ; Windows offers only registered applications in "Select an app to open this 'magnet' link"
  ; and in Default apps, once another program has claimed magnet links (#197): Tributary's own
  ; ProgID, its capabilities, and its entry in RegisteredApplications.
  WriteRegStr HKCU "Software\Classes\Tributary.Magnet" "" "Magnet link"
  WriteRegStr HKCU "Software\Classes\Tributary.Magnet" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\Tributary.Magnet\DefaultIcon" "" "$INSTDIR\tributary.exe,0"
  WriteRegStr HKCU "Software\Classes\Tributary.Magnet\shell\open\command" "" '"$INSTDIR\tributary.exe" "%1"'
  WriteRegStr HKCU "Software\Tributary\Capabilities" "ApplicationName" "Tributary"
  WriteRegStr HKCU "Software\Tributary\Capabilities" "ApplicationDescription" "Download manager for files, videos and torrents"
  WriteRegStr HKCU "Software\Tributary\Capabilities" "ApplicationIcon" "$INSTDIR\tributary.exe,0"
  WriteRegStr HKCU "Software\Tributary\Capabilities\URLAssociations" "magnet" "Tributary.Magnet"
  WriteRegStr HKCU "Software\RegisteredApplications" "Tributary" "Software\Tributary\Capabilities"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  DetailPrint "Removing browser integration..."
  nsExec::ExecToLog '"$INSTDIR\tributary-native-host.exe" unregister'
  !insertmacro TRIBUTARY_STOP_HOST
  ; Only remove the magnet handler if it still points at this installation.
  ReadRegStr $0 HKCU "Software\Classes\magnet\shell\open\command" ""
  StrCmp $0 '"$INSTDIR\tributary.exe" "%1"' 0 +2
    DeleteRegKey HKCU "Software\Classes\magnet"
  ; Tributary's registration as a magnet handler (#197), when it belongs to this installation.
  ReadRegStr $0 HKCU "Software\Classes\Tributary.Magnet\shell\open\command" ""
  StrCmp $0 '"$INSTDIR\tributary.exe" "%1"' 0 +4
    DeleteRegKey HKCU "Software\Classes\Tributary.Magnet"
    DeleteRegKey HKCU "Software\Tributary\Capabilities"
    DeleteRegValue HKCU "Software\RegisteredApplications" "Tributary"
!macroend
