# Tạo shortcut "Trợ lý Balatro" trên Desktop, trỏ tới bản đã build.
$ErrorActionPreference = "Stop"
$exe = Join-Path (Split-Path $PSScriptRoot) "target\release\balatro-tro-ly.exe"
if (-not (Test-Path $exe)) { throw "Chưa build: chạy 'cargo build --release' trước." }
$link = Join-Path ([Environment]::GetFolderPath("Desktop")) "Trợ lý Balatro.lnk"
$s = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
$s.TargetPath = $exe
$s.WorkingDirectory = Split-Path $exe
$s.Description = "Trợ lý chơi Balatro"
# Mượn icon của game nếu tìm thấy
$game = Join-Path ${env:ProgramFiles(x86)} "Steam\steamapps\common\Balatro\Balatro.exe"
if (Test-Path $game) { $s.IconLocation = "$game,0" }
$s.Save()
Write-Host "Đã tạo: $link"
