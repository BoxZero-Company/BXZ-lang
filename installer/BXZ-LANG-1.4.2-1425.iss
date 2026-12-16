#define AppName "BXZ-LANG"
#define AppVersion "1.4.2"
#define BuildNumber "1425"
#define AppPublisher "BoxZero"
#define AppExeName "bxz.exe"

[Setup]
AppId={{B8C6C27D-5B1D-4D4C-AF8B-142514251425}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion} (Build {#BuildNumber})
AppPublisher={#AppPublisher}
DefaultDirName={autopf}\BoxZero\BXZ-LANG
DefaultGroupName=BoxZero\BXZ-LANG
DisableProgramGroupPage=yes
OutputDir=..\dist
OutputBaseFilename=BXZ-LANG-1.4.2-build-1425-Setup
SetupIconFile=..\assets\bxz.ico
UninstallDisplayIcon={app}\bxz.exe
ArchitecturesInstallIn64BitMode=x64
ArchitecturesAllowed=x64
PrivilegesRequired=admin
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
VersionInfoVersion=1.4.2.1425
VersionInfoCompany=BoxZero
VersionInfoDescription=BXZ-LANG programming language
VersionInfoProductName=BXZ-LANG
VersionInfoProductVersion=1.4.2
CloseApplications=yes
RestartApplications=no
OutputManifestFile=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "addtopath"; Description: "Add BXZ-LANG to the system PATH"; GroupDescription: "Integration:"; Flags: checkedonce
Name: "fileassoc"; Description: "Associate .bxz files with BXZ-LANG"; GroupDescription: "Integration:"; Flags: checkedonce
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts:"; Flags: unchecked

[Files]
Source: "..\target\release\bxz.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\*"; DestDir: "{app}\assets"; Flags: recursesubdirs createallsubdirs ignoreversion
Source: "..\examples\*"; DestDir: "{app}\examples"; Flags: recursesubdirs createallsubdirs ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\RELEASE-1.4.2.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\BXZ-LANG"; Filename: "{app}\bxz.exe"; Parameters: "--help"; IconFilename: "{app}\assets\bxz.ico"
Name: "{autodesktop}\BXZ-LANG"; Filename: "{app}\bxz.exe"; Parameters: "--help"; IconFilename: "{app}\assets\bxz.ico"; Tasks: desktopicon

[Registry]
Root: HKCR; Subkey: ".bxz"; ValueType: string; ValueName: ""; ValueData: "BXZLang.Source"; Flags: uninsdeletevalue; Tasks: fileassoc
Root: HKCR; Subkey: "BXZLang.Source"; ValueType: string; ValueName: ""; ValueData: "BXZ-LANG Source File"; Flags: uninsdeletekey; Tasks: fileassoc
Root: HKCR; Subkey: "BXZLang.Source\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\assets\bxz-file.ico,0"; Tasks: fileassoc
Root: HKCR; Subkey: "BXZLang.Source\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\bxz.exe"" ""%1"""; Tasks: fileassoc

[Code]
const
  EnvironmentKey = 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment';

function AddPath(Path: string): Boolean;
var
  CurrentPath: string;
begin
  if not RegQueryStringValue(HKLM, EnvironmentKey, 'Path', CurrentPath) then
    CurrentPath := '';
  if Pos(';' + Lowercase(Path) + ';', ';' + Lowercase(CurrentPath) + ';') = 0 then
  begin
    if (CurrentPath <> '') and (CurrentPath[Length(CurrentPath)] <> ';') then
      CurrentPath := CurrentPath + ';';
    CurrentPath := CurrentPath + Path;
    Result := RegWriteStringValue(HKLM, EnvironmentKey, 'Path', CurrentPath);
  end
  else Result := True;
end;

procedure RemovePath(Path: string);
var
  CurrentPath, Parts, Item: string;
  I, StartAt: Integer;
begin
  if not RegQueryStringValue(HKLM, EnvironmentKey, 'Path', CurrentPath) then exit;
  Parts := ''; StartAt := 1;
  for I := 1 to Length(CurrentPath) + 1 do
    if (I > Length(CurrentPath)) or (CurrentPath[I] = ';') then
    begin
      Item := Trim(Copy(CurrentPath, StartAt, I - StartAt));
      if (Item <> '') and (CompareText(Item, Path) <> 0) then
      begin
        if Parts <> '' then Parts := Parts + ';';
        Parts := Parts + Item;
      end;
      StartAt := I + 1;
    end;
  RegWriteStringValue(HKLM, EnvironmentKey, 'Path', Parts);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
    AddPath(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RemovePath(ExpandConstant('{app}'));
end;
