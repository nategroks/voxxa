; The look of voxxa's setup. cxx-library.nsh includes this file in front of Tauri's pages.
;
; The pages stay NSIS's own, with everything they do: Windows' window for choosing a folder, the check of the path and of the
; room on the disk, the bar and its number. Here each one gets a "show" function, which calls our plugin (look/voxxalook.c):
; that one moves the parts of the page and paints.
;
; When the plugin does not load, or cannot do its work, NSIS sets the error flag and goes on with the next line. So every call
; has its way back right after it. For a page, that is the page as NSIS made it: the plugin changes nothing before it is sure.
; Texts for the plugin go over in $0 to $2. On the stack they would stay when it does not load, and the next one who takes
; something from there would get them. Tauri's script keeps nothing in these three from one page to the next.
; And no timer of the script: NSIS installs on a thread of its own, and both would use the same variables at the same moment.

!if ! /FileExists "${__FILEDIR__}\look\voxxalook.dll"
  !error "The plugin that paints the setup is not there. Make it first: python -I scripts/release/setup_look.py"
!endif
!addplugindir /x86-unicode "${__FILEDIR__}\look"

; A file that cannot be written, because a voxxa still runs or another program holds it: NSIS asks, and by itself it also offers
; "Ignore". That one went on without the file, to "voxxa is ready.". So there is only "Retry" and "Cancel". It holds for each
; file that the script names below this line. A silent setup cannot ask: it stops there and ends with 2.
AllowSkipFiles off

; The uninstaller comes with an instruction of its own (WriteUninstaller), and the line above says nothing of that one: it keeps an
; old file that it cannot write, asks nobody, and the setup goes on to "voxxa is ready.". So the old one is opened for writing in
; front of the first file, which changes nothing in it. The words and the two buttons are NSIS's own for a file. A file that is
; read-only is no hindrance to WriteUninstaller, so it is none here.
!macro VoxxaUninstallerIsFree
  StrCpy $0 "$INSTDIR\uninstall.exe" ; NSIS's words name what is in $0
  voxxa_uninstaller:
  ${If} ${FileExists} $0
    SetFileAttributes $0 NORMAL
    ClearErrors
    FileOpen $1 $0 a
    ${If} ${Errors}
      MessageBox MB_RETRYCANCEL|MB_ICONSTOP $(^FileError_NoIgnore) /SD IDCANCEL IDRETRY voxxa_uninstaller
      Abort "$(^CantWrite)$0"
    ${EndIf}
    FileClose $1
  ${EndIf}
!macroend

; No welcome: the first page asks for the folder. Tauri has named the function that leaves this page out by now, and NSIS stops
; when the next page names it again.
!macroundef MUI_PAGE_WELCOME
!macro MUI_PAGE_WELCOME
  !undef MUI_PAGE_CUSTOMFUNCTION_PRE
!macroend

!macroundef MUI_PAGE_DIRECTORY
!macro MUI_PAGE_DIRECTORY
  Function VoxxaFolderPage
    ; This is the first page a person sees, but not the first one of the script: "Back" would close the setup without a word.
    GetDlgItem $0 $HWNDPARENT 3
    ShowWindow $0 ${SW_HIDE}
    StrCpy $0 "Choose Install Location"
    StrCpy $1 $(^InstallBtn)
    ClearErrors
    voxxalook::folder
    ${If} ${Errors}
      ClearErrors
    ${EndIf}
  FunctionEnd
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW VoxxaFolderPage
  !insertmacro MUI_PAGE_INIT
  !insertmacro MUI_PAGEDECLARATION_DIRECTORY
!macroend

!macroundef MUI_PAGE_INSTFILES
!macro MUI_PAGE_INSTFILES
  Function VoxxaInstallingPage
    StrCpy $0 "Installing voxxa..."
    StrCpy $1 "Installing voxxa"
    ClearErrors
    voxxalook::installing
    ${If} ${Errors}
      ClearErrors
    ${EndIf}
  FunctionEnd
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW VoxxaInstallingPage
  !insertmacro MUI_PAGE_INIT
  !insertmacro MUI_PAGEDECLARATION_INSTFILES
!macroend

; The last file is in: the bar stands full for half a second, then the setup goes on to its last page by itself, in NSIS's own way
; (SetAutoClose). Tauri puts this macro behind its last step. Whoever had to stop never gets here, and NSIS stays on the page with
; the reason. The few lines that Tauri still has after it would leave the bar a little short of its end: so its range ends here.
; A silent setup and an update from inside voxxa (/P) have no last page. They wait for nothing.
!macro NSIS_HOOK_POSTINSTALL
  ${IfNot} ${Silent}
  ${AndIf} $PassiveMode <> 1
    SendMessage $mui.InstFilesPage.ProgressBar ${PBM_SETRANGE32} 0 1
    Sleep 500
    SetAutoClose true
  ${EndIf}
!macroend

!macroundef MUI_PAGE_FINISH
!macro MUI_PAGE_FINISH
  Function VoxxaReadyPage
    ClearErrors
    voxxalook::ready
    ${If} ${Errors}
      ClearErrors
    ${EndIf}
  FunctionEnd
  !define MUI_FINISHPAGE_TITLE "voxxa is ready."
  !define MUI_FINISHPAGE_RUN_TEXT "Open voxxa"
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW VoxxaReadyPage
  !insertmacro MUI_PAGE_INIT
  !insertmacro MUI_PAGEDECLARATION_FINISH
!macroend
