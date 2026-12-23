# Makes a desktop shortcut, "Trợ lý Balatro", to the built app.
$ErrorActionPreference = "Stop"
$exe = Join-Path (Split-Path $PSScriptRoot) "target\release\balatro-tro-ly.exe"
if (-not (Test-Path $exe)) { throw "Not built yet: run 'cargo build --release' first." }
$link = Join-Path ([Environment]::GetFolderPath("Desktop")) "Trợ lý Balatro.lnk"
$s = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
$s.TargetPath = $exe
$s.WorkingDirectory = Split-Path $exe
$s.Description = "Balatro advisor"
# The game's icon, if it's found
$game = Join-Path ${env:ProgramFiles(x86)} "Steam\steamapps\common\Balatro\Balatro.exe"
if (Test-Path $game) { $s.IconLocation = "$game,0" }
$s.Save()
Write-Host "Created: $link"
