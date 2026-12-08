; Native current-user installation. Updater invocations use /S and /D=<installation directory>.
Unicode true
RequestExecutionLevel user
SetCompressor /SOLID lzma
!include "MUI2.nsh"
!include "Sections.nsh"
!include "FileFunc.nsh"

Name "Differ"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\Differ"
InstallDirRegKey HKCU "Software\Differ" "InstallDir"
Icon "${SOURCE}\winc.ico"
UninstallIcon "${SOURCE}\winc.ico"
VIProductVersion "${VIVERSION}"
VIAddVersionKey /LANG=1033 "ProductName" "Differ"
VIAddVersionKey /LANG=1033 "FileDescription" "Differ installer"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "DEEIX"
!ifdef SIGN_SCRIPT
  !uninstfinalize 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "${SIGN_SCRIPT}" -FilePath "%1"' = 0
!endif
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${SOURCE}\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\differ.exe"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"

; The optional section that lists differ under the supported file types.
LangString FileTypesSection ${LANG_ENGLISH} "Associate file types"
LangString FileTypesSection ${LANG_SIMPCHINESE} "关联文件类型"
LangString FileTypesText ${LANG_ENGLISH} "Lists Differ among the programs for source and text files. A type opened with Differ by default then shows its own document icon. Windows may ask once which program to use for these files."
LangString FileTypesText ${LANG_SIMPCHINESE} "把 Differ 列为源代码和文本文件的可选程序。设为默认程序的类型会显示各自的文档图标。Windows 可能会询问一次用哪个程序打开这些文件。"

; Explorer context menu labels, in the installer's language.
LangString OpenFileVerb ${LANG_ENGLISH} "Open with Differ"
LangString OpenFileVerb ${LANG_SIMPCHINESE} "通过 Differ 打开"
LangString OpenFolderVerb ${LANG_ENGLISH} "Open in Differ"
LangString OpenFolderVerb ${LANG_SIMPCHINESE} "在 Differ 中打开"

; Types differ can open, listed under Applications\differ.exe\SupportedTypes: differ appears in
; "Open with" > "Choose another app" for them. Nothing is written under the types themselves unless
; the optional file types section is selected, so Windows keeps their default program and icon and
; does not ask which program to use; scripts still run on double-click. Keep this list the same as
; FileTypes in installer.wxs.
; Registry keys ignore case; upper case gives the "JSON File" name the shell shows for a type.
; The second argument names the type's document icon in the icons folder (release/windows/icons).
!macro ForEachFileType Action
  !insertmacro ${Action} ASD code
  !insertmacro ${Action} ASH script
  !insertmacro ${Action} ASTRO markup
  !insertmacro ${Action} ATOM markup
  !insertmacro ${Action} AXAML markup
  !insertmacro ${Action} BASH script
  !insertmacro ${Action} BB code
  !insertmacro ${Action} BZL python
  !insertmacro ${Action} C c
  !insertmacro ${Action} CC c
  !insertmacro ${Action} CFG config
  !insertmacro ${Action} CJ code
  !insertmacro ${Action} CJS javascript
  !insertmacro ${Action} CL code
  !insertmacro ${Action} CLJ code
  !insertmacro ${Action} CLJC code
  !insertmacro ${Action} CLJS code
  !insertmacro ${Action} CLS markup
  !insertmacro ${Action} CMAKE code
  !insertmacro ${Action} CODE-WORKSPACE project
  !insertmacro ${Action} CONF config
  !insertmacro ${Action} CPP c
  !insertmacro ${Action} CPPM c
  !insertmacro ${Action} CS code
  !insertmacro ${Action} CSPROJ markup
  !insertmacro ${Action} CSS style
  !insertmacro ${Action} CSV table
  !insertmacro ${Action} CSX code
  !insertmacro ${Action} CTS typescript
  !insertmacro ${Action} CU c
  !insertmacro ${Action} CUH c
  !insertmacro ${Action} CXX c
  !insertmacro ${Action} DART code
  !insertmacro ${Action} DESKTOP config
  !insertmacro ${Action} DIFF text
  !insertmacro ${Action} DOCKERFILE config
  !insertmacro ${Action} DTS code
  !insertmacro ${Action} DTSI code
  !insertmacro ${Action} DTX markup
  !insertmacro ${Action} EDN code
  !insertmacro ${Action} ENV config
  !insertmacro ${Action} EPUB text
  !insertmacro ${Action} ERL code
  !insertmacro ${Action} ESCRIPT code
  !insertmacro ${Action} ETS code
  !insertmacro ${Action} EX code
  !insertmacro ${Action} EXS code
  !insertmacro ${Action} FISH script
  !insertmacro ${Action} FS code
  !insertmacro ${Action} FSI code
  !insertmacro ${Action} FSPROJ markup
  !insertmacro ${Action} FSX code
  !insertmacro ${Action} GD code
  !insertmacro ${Action} GEMSPEC code
  !insertmacro ${Action} GEOJSON json
  !insertmacro ${Action} GO go
  !insertmacro ${Action} GODOT config
  !insertmacro ${Action} GQL code
  !insertmacro ${Action} GRADLE code
  !insertmacro ${Action} GRAPHQL code
  !insertmacro ${Action} GRAPHQLS code
  !insertmacro ${Action} GROOVY code
  !insertmacro ${Action} H c
  !insertmacro ${Action} HCL code
  !insertmacro ${Action} HH c
  !insertmacro ${Action} HPP c
  !insertmacro ${Action} HRL code
  !insertmacro ${Action} HS code
  !insertmacro ${Action} HSC code
  !insertmacro ${Action} HTM markup
  !insertmacro ${Action} HTML markup
  !insertmacro ${Action} HTTP code
  !insertmacro ${Action} HXX c
  !insertmacro ${Action} INF config
  !insertmacro ${Action} INI config
  !insertmacro ${Action} INL c
  !insertmacro ${Action} INO c
  !insertmacro ${Action} IPP c
  !insertmacro ${Action} IPR project
  !insertmacro ${Action} IXX c
  !insertmacro ${Action} JAI code
  !insertmacro ${Action} JAVA code
  !insertmacro ${Action} JBUILDER code
  !insertmacro ${Action} JL code
  !insertmacro ${Action} JS javascript
  !insertmacro ${Action} JSON json
  !insertmacro ${Action} JSON5 json
  !insertmacro ${Action} JSONC json
  !insertmacro ${Action} JSONL json
  !insertmacro ${Action} JSX javascript
  !insertmacro ${Action} KML markup
  !insertmacro ${Action} KSH script
  !insertmacro ${Action} KT code
  !insertmacro ${Action} KTS code
  !insertmacro ${Action} LESS style
  !insertmacro ${Action} LIQUID markup
  !insertmacro ${Action} LISP code
  !insertmacro ${Action} LOG text
  !insertmacro ${Action} LSP code
  !insertmacro ${Action} LTX markup
  !insertmacro ${Action} LUA code
  !insertmacro ${Action} LUAU code
  !insertmacro ${Action} M code
  !insertmacro ${Action} MAK script
  !insertmacro ${Action} MARKDOWN markdown
  !insertmacro ${Action} MD markdown
  !insertmacro ${Action} MDOWN markdown
  !insertmacro ${Action} MERMAID code
  !insertmacro ${Action} MJS javascript
  !insertmacro ${Action} MK script
  !insertmacro ${Action} MKD markdown
  !insertmacro ${Action} MKDN markdown
  !insertmacro ${Action} ML code
  !insertmacro ${Action} MLI code
  !insertmacro ${Action} MLL code
  !insertmacro ${Action} MLY code
  !insertmacro ${Action} MM code
  !insertmacro ${Action} MMD code
  !insertmacro ${Action} MTS typescript
  !insertmacro ${Action} NDJSON json
  !insertmacro ${Action} NIX code
  !insertmacro ${Action} NJK markup
  !insertmacro ${Action} NOMAD code
  !insertmacro ${Action} NU script
  !insertmacro ${Action} NUNJUCKS markup
  !insertmacro ${Action} NUSPEC markup
  !insertmacro ${Action} PATCH text
  !insertmacro ${Action} PDF text
  !insertmacro ${Action} PHP code
  !insertmacro ${Action} PHP3 code
  !insertmacro ${Action} PHP4 code
  !insertmacro ${Action} PHP5 code
  !insertmacro ${Action} PHP8 code
  !insertmacro ${Action} PHPS code
  !insertmacro ${Action} PHTML code
  !insertmacro ${Action} PL code
  !insertmacro ${Action} PLIST markup
  !insertmacro ${Action} PM code
  !insertmacro ${Action} POD code
  !insertmacro ${Action} PODSPEC code
  !insertmacro ${Action} PROPERTIES config
  !insertmacro ${Action} PROPS markup
  !insertmacro ${Action} PROTO code
  !insertmacro ${Action} PS1 script
  !insertmacro ${Action} PSD1 script
  !insertmacro ${Action} PSGI code
  !insertmacro ${Action} PSM1 script
  !insertmacro ${Action} PY python
  !insertmacro ${Action} PYI python
  !insertmacro ${Action} R code
  !insertmacro ${Action} RAKE code
  !insertmacro ${Action} RB code
  !insertmacro ${Action} RBI code
  !insertmacro ${Action} REST code
  !insertmacro ${Action} RESX markup
  !insertmacro ${Action} ROCKSPEC code
  !insertmacro ${Action} RPROFILE code
  !insertmacro ${Action} RS rust
  !insertmacro ${Action} RSS markup
  !insertmacro ${Action} SASS style
  !insertmacro ${Action} SC code
  !insertmacro ${Action} SCALA code
  !insertmacro ${Action} SCSS style
  !insertmacro ${Action} SERVICE config
  !insertmacro ${Action} SH script
  !insertmacro ${Action} SQL code
  !insertmacro ${Action} STAR python
  !insertmacro ${Action} STORYBOARD markup
  !insertmacro ${Action} STY markup
  !insertmacro ${Action} SUBLIME-PROJECT project
  !insertmacro ${Action} SV code
  !insertmacro ${Action} SVELTE markup
  !insertmacro ${Action} SVG markup
  !insertmacro ${Action} SVH code
  !insertmacro ${Action} SWIFT code
  !insertmacro ${Action} T code
  !insertmacro ${Action} TAB table
  !insertmacro ${Action} TARGETS markup
  !insertmacro ${Action} TEX markup
  !insertmacro ${Action} TF code
  !insertmacro ${Action} TFTEST code
  !insertmacro ${Action} TFVARS code
  !insertmacro ${Action} TOML config
  !insertmacro ${Action} TPP c
  !insertmacro ${Action} TRES config
  !insertmacro ${Action} TS typescript
  !insertmacro ${Action} TSCN config
  !insertmacro ${Action} TSV table
  !insertmacro ${Action} TSX typescript
  !insertmacro ${Action} TXT text
  !insertmacro ${Action} TYP code
  !insertmacro ${Action} V code
  !insertmacro ${Action} VBPROJ markup
  !insertmacro ${Action} VCXPROJ markup
  !insertmacro ${Action} VH code
  !insertmacro ${Action} VUE markup
  !insertmacro ${Action} WEBMANIFEST json
  !insertmacro ${Action} WINC-PROJECT project
  !insertmacro ${Action} WSDL markup
  !insertmacro ${Action} WXML markup
  !insertmacro ${Action} WXS code
  !insertmacro ${Action} WXSS style
  !insertmacro ${Action} XAML markup
  !insertmacro ${Action} XCSCHEME markup
  !insertmacro ${Action} XHTML markup
  !insertmacro ${Action} XIB markup
  !insertmacro ${Action} XML markup
  !insertmacro ${Action} XSD markup
  !insertmacro ${Action} XSL markup
  !insertmacro ${Action} XSLT markup
  !insertmacro ${Action} YAML config
  !insertmacro ${Action} YML config
  !insertmacro ${Action} ZIG code
  !insertmacro ${Action} ZON code
  !insertmacro ${Action} ZSH script
!macroend

; Types earlier versions registered: unregistered on install and uninstall, so upgrading also repairs
; them. Installing over an older version leaves its registry entries for types no longer listed.
!macro ForEachRetiredFileType Action
  !insertmacro ${Action} BAT file
  !insertmacro ${Action} CMD file
!macroend

; The differ.<type> ProgID is not listed under any type. Earlier versions listed it in the type's
; OpenWithProgids, and a user who then chose differ as the default program has a choice that names
; this ProgID; keeping it keeps that choice working.
; The verb under SystemFileAssociations adds "Open with Differ" to the type's context menu without
; changing its default program. Windows 11 shows it under "Show more options".
; The ProgID carries the type's own document icon. Explorer shows it for a type whose chosen program
; is this ProgID; a choice made through "Open with" names differ.exe instead and shows its icon.
!macro RegisterFileType Type Icon
  WriteRegStr HKCU "Software\Classes\Applications\differ.exe\SupportedTypes" ".${Type}" ""
  WriteRegStr HKCU "Software\Classes\differ.${Type}" "" "${Type} File"
  WriteRegStr HKCU "Software\Classes\differ.${Type}\DefaultIcon" "" "$INSTDIR\icons\${Icon}.ico"
  WriteRegStr HKCU "Software\Classes\differ.${Type}\shell\open\command" "" '"$INSTDIR\differ.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\differ" "" "$(OpenFileVerb)"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\differ" "Icon" "$INSTDIR\differ.exe,0"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\differ\command" "" '"$INSTDIR\differ.exe" "%1"'
!macroend

; Removes the entry earlier versions added to the type's OpenWithProgids. A new handler listed there
; makes Windows ask which program to use the next time such a file is opened.
!macro UnlistFileType Type Icon
  DeleteRegValue HKCU "Software\Classes\.${Type}\OpenWithProgids" "differ.${Type}"
  DeleteRegKey /ifempty HKCU "Software\Classes\.${Type}\OpenWithProgids"
  DeleteRegKey /ifempty HKCU "Software\Classes\.${Type}"
!macroend

; Lists the ProgID under the type, on the user's request (the optional "file types" section). The
; type's default program is not changed; choosing differ for it then shows the type's document icon.
!macro ListFileType Type Icon
  WriteRegStr HKCU "Software\Classes\.${Type}\OpenWithProgids" "differ.${Type}" ""
!macroend

!macro UnregisterFileType Type Icon
  !insertmacro UnlistFileType ${Type} ${Icon}
  DeleteRegKey HKCU "Software\Classes\differ.${Type}"
  DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\differ"
  DeleteRegKey /ifempty HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell"
  DeleteRegKey /ifempty HKCU "Software\Classes\SystemFileAssociations\.${Type}"
!macroend

; "Open in Differ" on a folder and on the empty space inside one (also the desktop); %V is that folder.
!macro RegisterFolderVerb Key
  WriteRegStr HKCU "Software\Classes\${Key}\shell\differ" "" "$(OpenFolderVerb)"
  WriteRegStr HKCU "Software\Classes\${Key}\shell\differ" "Icon" "$INSTDIR\differ.exe,0"
  WriteRegStr HKCU "Software\Classes\${Key}\shell\differ\command" "" '"$INSTDIR\differ.exe" "%V"'
!macroend

!macro UnregisterFolderVerb Key
  DeleteRegKey HKCU "Software\Classes\${Key}\shell\differ"
!macroend

; The winc: URL scheme: winc://file/<absolute path>[:line[:column]] opens a file or folder in differ,
; which receives the whole link as its argument.
!macro RegisterUrlScheme
  WriteRegStr HKCU "Software\Classes\winc" "" "URL:Differ"
  WriteRegStr HKCU "Software\Classes\winc" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\winc\DefaultIcon" "" "$INSTDIR\differ.exe,0"
  WriteRegStr HKCU "Software\Classes\winc\shell\open\command" "" '"$INSTDIR\differ.exe" "%1"'
!macroend

; SHCNE_ASSOCCHANGED: the shell refreshes its icons and "Open with" lists.
!macro NotifyAssociationsChanged
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

; Adds the command-line launchers to the user's Path or removes them. A failure leaves differ usable.
!macro UpdateUserPath ACTION
  InitPluginsDir
  File "/oname=$PLUGINSDIR\path.ps1" "${SOURCE}\path.ps1"
  nsExec::Exec 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$PLUGINSDIR\path.ps1" -Action ${ACTION} -Directory "$INSTDIR\bin"'
  Pop $0
!macroend

; These files belong to processes that exit shortly after differ does, so they can still be open:
; winc-watch inside a WSL distribution, OpenConsole.exe and conpty.dll with a closing terminal.
; Waits up to 5 s; a file that stays open keeps the old copy until the next update.
!macro InstallRetrying NAME
  !define /redef RETRY ${__COUNTER__}
  SetOverwrite try
  StrCpy $1 0
  retry_install_${RETRY}:
    ClearErrors
    File "${SOURCE}\${NAME}"
    IfErrors 0 retry_installed_${RETRY}
    IntOp $1 $1 + 1
    IntCmp $1 20 retry_installed_${RETRY}
    Sleep 250
    Goto retry_install_${RETRY}
  retry_installed_${RETRY}:
  SetOverwrite on
!macroend

!macro DeleteRetrying NAME
  !define /redef RETRY ${__COUNTER__}
  StrCpy $1 0
  retry_delete_${RETRY}:
    Delete "$INSTDIR\${NAME}"
    IfFileExists "$INSTDIR\${NAME}" 0 retry_deleted_${RETRY}
    IntOp $1 $1 + 1
    IntCmp $1 20 retry_deleted_${RETRY}
    Sleep 250
    Goto retry_delete_${RETRY}
  retry_deleted_${RETRY}:
!macroend

Section "Differ" SEC_MAIN
  SectionIn RO
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${SOURCE}\differ.exe"
  File "${SOURCE}\winc-pty.exe"
  !insertmacro InstallRetrying "OpenConsole.exe"
  !insertmacro InstallRetrying "conpty.dll"
  !insertmacro InstallRetrying "winc-watch"
  File "${SOURCE}\winc-server-Linux-x86_64"
  File "${SOURCE}\winc-server-Linux-aarch64"
  File "${SOURCE}\winc.ico"
  File "${SOURCE}\LICENSE"
  File "${SOURCE}\NOTICE"
  File "${SOURCE}\nsis\winc-installation"
  SetOutPath "$INSTDIR\bin"
  File "${SOURCE}\bin\differ"
  File "${SOURCE}\bin\differ.cmd"
  SetOutPath "$INSTDIR\icons"
  File "${SOURCE}\icons\*.ico"
  SetOutPath "$INSTDIR"
  !insertmacro UpdateUserPath "Add"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "Software\Differ" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\differ" "DisplayName" "Differ"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\differ" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\differ" "Publisher" "Differ"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\differ" "DisplayIcon" "$INSTDIR\winc.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\differ" "UninstallString" '$\"$INSTDIR\uninstall.exe$\"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\differ" "QuietUninstallString" '$\"$INSTDIR\uninstall.exe$\" /S'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\differ" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\differ" "NoRepair" 1
  ; The Start menu shows a shortcut's file name, and creating Differ.lnk over an existing differ.lnk
  ; keeps the existing file name, so any shortcut of that name is removed first.
  Delete "$SMPROGRAMS\differ.lnk"
  CreateShortcut "$SMPROGRAMS\Differ.lnk" "$INSTDIR\differ.exe" "" "$INSTDIR\winc.ico"
  WriteRegStr HKCU "Software\Classes\Applications\differ.exe" "FriendlyAppName" "Differ"
  WriteRegStr HKCU "Software\Classes\Applications\differ.exe\DefaultIcon" "" "$INSTDIR\differ.exe,0"
  WriteRegStr HKCU "Software\Classes\Applications\differ.exe\shell\open\command" "" '"$INSTDIR\differ.exe" "%1"'
  !insertmacro ForEachRetiredFileType UnregisterFileType
  !insertmacro ForEachFileType UnlistFileType
  !insertmacro ForEachFileType RegisterFileType
  !insertmacro RegisterFolderVerb "Directory"
  !insertmacro RegisterFolderVerb "Directory\Background"
  !insertmacro RegisterUrlScheme
  ; The optional section below records the choice again when it is selected.
  DeleteRegValue HKCU "Software\Differ" "FileTypes"
  !insertmacro NotifyAssociationsChanged
SectionEnd

; Off by default: a handler listed under a type makes Windows ask which program to use.
Section /o "$(FileTypesSection)" SEC_FILE_TYPES
  !insertmacro ForEachFileType ListFileType
  WriteRegDWORD HKCU "Software\Differ" "FileTypes" 1
  !insertmacro NotifyAssociationsChanged
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_FILE_TYPES} "$(FileTypesText)"
!insertmacro MUI_FUNCTION_DESCRIPTION_END

; The earlier choice is kept: updates run silently and show no page. /FILETYPES=1 or /FILETYPES=0 on
; the command line, before /D, sets it for a silent installation.
Function .onInit
  ReadRegDWORD $0 HKCU "Software\Differ" "FileTypes"
  ${GetParameters} $1
  ClearErrors
  ${GetOptions} $1 "/FILETYPES=" $2
  IfErrors file_types_decided
  StrCpy $0 $2
  file_types_decided:
  StrCmp $0 "1" 0 file_types_done
  !insertmacro SelectSection ${SEC_FILE_TYPES}
  file_types_done:
FunctionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\Differ.lnk"
  Delete "$INSTDIR\differ.exe"
  Delete "$INSTDIR\winc-pty.exe"
  !insertmacro DeleteRetrying "OpenConsole.exe"
  !insertmacro DeleteRetrying "conpty.dll"
  !insertmacro DeleteRetrying "winc-watch"
  Delete "$INSTDIR\winc-server-Linux-x86_64"
  Delete "$INSTDIR\winc-server-Linux-aarch64"
  Delete "$INSTDIR\winc.ico"
  Delete "$INSTDIR\winc-installation"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE"
  Delete "$INSTDIR\uninstall.exe"
  !insertmacro UpdateUserPath "Remove"
  Delete "$INSTDIR\bin\differ"
  Delete "$INSTDIR\bin\differ.cmd"
  RMDir "$INSTDIR\bin"
  Delete "$INSTDIR\icons\*.ico"
  RMDir "$INSTDIR\icons"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Differ"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\differ"
  !insertmacro ForEachFileType UnregisterFileType
  !insertmacro ForEachRetiredFileType UnregisterFileType
  !insertmacro UnregisterFolderVerb "Directory"
  !insertmacro UnregisterFolderVerb "Directory\Background"
  DeleteRegKey HKCU "Software\Classes\Applications\differ.exe"
  DeleteRegKey HKCU "Software\Classes\winc"
  !insertmacro NotifyAssociationsChanged
SectionEnd
