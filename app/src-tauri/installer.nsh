; Leave nothing starting with Windows after an uninstall.
!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Keyledge"
!macroend
