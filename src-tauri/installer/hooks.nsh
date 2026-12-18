; Removes what STM adds to Windows itself. Updates keep it.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    nsExec::Exec 'schtasks /Delete /TN "Simple Task Manager" /F'
    Pop $0
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "SimpleTaskManager"
  ${EndIf}
!macroend
