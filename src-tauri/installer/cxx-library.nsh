; Before the setup file changes anything: is Microsoft's C++ library there? If not, get it from Microsoft.
;
; whisper.cpp and ONNX Runtime use msvcp140.dll, and Windows does not bring it: without it voxxa does not start. Tauri puts
; this file in front of its pages (bundle.windows.nsis.installerHooks). cxx-library.wxs is the same rule for the MSI.
; Tauri takes one file there, so this one also brings the setup's look.
!include "${__FILEDIR__}\look.nsh"

; The lowest library that is safe for our build, 14.44. Microsoft's rule is that the library is never older than the build
; tools that made the program, and ours are 14.44. It is no formality: since 14.40 a std::mutex starts without the library's
; help, and a library from before 14.40 then uses one that it never set up, and the program crashes.
;   https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist
;   https://github.com/microsoft/STL/wiki/VS-2022-Changelog (VS 2022 17.10, "mutex")
; Newer build tools on the PC that makes the release: a new number here and in cxx-library.wxs.
!define VOXXA_LOWEST_MINOR 44
!define VOXXA_LIBRARY "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\X64"

; Before the first page: one of Tauri's pages takes an older voxxa off, and that one must stay when the library does not
; come. A silent setup (/S) has no pages and takes nothing off: it looks in front of the first file, in the macro below.
!define MUI_CUSTOMFUNCTION_GUIINIT VoxxaCxxLibrary
Var VoxxaLibraryIsThere

Function VoxxaCxxLibrary
  SetRegView 64
  ReadRegDWORD $0 HKLM "${VOXXA_LIBRARY}" "Installed"
  ReadRegDWORD $1 HKLM "${VOXXA_LIBRARY}" "Major"
  ReadRegDWORD $2 HKLM "${VOXXA_LIBRARY}" "Minor"
  ; A number that is not there is "", and "" counts as 0.
  ${If} $0 <> 1
  ${OrIf} $1 <> 14
  ${OrIf} $2 < ${VOXXA_LOWEST_MINOR}
    MessageBox MB_OK|MB_ICONINFORMATION "voxxa needs a free helper file from Microsoft. Many programs use it, but this PC doesn't have it yet. I'll get it now. Windows will ask if that's OK. Press ${U+201C}Yes${U+201D}." /SD IDOK
    ; The setup has no window yet, and the download can take minutes. So our plugin shows one (look/voxxalook.c), and NSIS's own
    ; small banner takes its place where the plugin does not load.
    ${IfNot} ${Silent}
      StrCpy $0 "voxxa Setup"
      StrCpy $1 "Testing internet connection"
      StrCpy $2 "Getting the free helper file from Microsoft..."
      ClearErrors
      voxxalook::internet
      ${If} ${Errors}
        Banner::show /set 76 "Getting the free helper file from Microsoft..." "voxxa"
      ${EndIf}
    ${EndIf}

    ; Windows' own download. NSISdl, which comes with NSIS, speaks plain HTTP only, even when the address says https.
    ; StrCmp compares texts, so an "error" is not taken for the number 0.
    InitPluginsDir
    System::Call 'urlmon::URLDownloadToFileW(p 0, w "https://aka.ms/vc14/vc_redist.x64.exe", w "$PLUGINSDIR\vc_redist.x64.exe", i 0, p 0) i .r0'
    StrCmp $0 0 0 voxxa_no_library
    ; The file is here: from now on the window says nothing about the internet.
    ${IfNot} ${Silent}
      ClearErrors
      voxxalook::came
      ${If} ${Errors}
        ClearErrors
      ${EndIf}
    ${EndIf}

    ; Whole, and signed by Microsoft? A guest network answers with its own page, and that is no error for the download.
    ; The file is named from its own folder, so no letter in the path can end the command early.
    ; PSModulePath goes first: PowerShell 7 hands the folders of its modules on to a setup that is started from it, and
    ; Windows' own PowerShell cannot load them. Without the variable it takes its own.
    ;   https://learn.microsoft.com/powershell/module/microsoft.powershell.core/about/about_psmodulepath
    System::Call 'kernel32::SetEnvironmentVariableW(w "PSModulePath", p 0)'
    SetOutPath $PLUGINSDIR
    nsExec::Exec `"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -Command "$$s = Get-AuthenticodeSignature -LiteralPath .\vc_redist.x64.exe; if ($$s.Status -eq 'Valid' -and $$s.SignerCertificate.Subject -like 'CN=Microsoft Corporation, O=Microsoft Corporation, *') { exit 0 }; exit 1"`
    Pop $0
    StrCmp $0 0 0 voxxa_no_library

    ; It asks for an administrator by itself, and only it runs as one: voxxa's own setup never does.
    ${If} ${Silent}
      StrCpy $3 /quiet
    ${Else}
      StrCpy $3 /passive
    ${EndIf}
    ClearErrors
    ExecWait '"$PLUGINSDIR\vc_redist.x64.exe" /install $3 /norestart' $0
    IfErrors voxxa_no_library
    ; Good too: 1638, a newer one is there; 3010, it is in, and Windows tidies up at the next restart.
    StrCmp $0 0 voxxa_has_library
    StrCmp $0 1638 voxxa_has_library
    StrCmp $0 3010 voxxa_has_library

    voxxa_no_library:
      ${IfNot} ${Silent}
        ClearErrors
        voxxalook::lost
        ${If} ${Errors}
          Banner::destroy
        ${EndIf}
      ${EndIf}
      ; In a silent setup Tauri has made voxxa's folder by now. It goes again, unless an older voxxa is in it.
      SetOutPath $TEMP
      RMDir $INSTDIR
      MessageBox MB_OK|MB_ICONEXCLAMATION "I couldn't get the helper file from Microsoft. Check the internet, then open this file again." /SD IDOK
      SetErrorLevel 2
      Quit

    voxxa_has_library:
      ${IfNot} ${Silent}
        ClearErrors
        voxxalook::gone
        ${If} ${Errors}
          Banner::destroy
        ${EndIf}
      ${EndIf}
      ; Out of the setup's own folder, or Windows cannot delete that one at the end.
      SetOutPath $TEMP
  ${EndIf}
  StrCpy $VoxxaLibraryIsThere 1
FunctionEnd

!macro NSIS_HOOK_PREINSTALL
  ${If} $VoxxaLibraryIsThere <> 1
    Call VoxxaCxxLibrary
    SetOutPath $INSTDIR
  ${EndIf}
  !insertmacro VoxxaUninstallerIsFree
!macroend
