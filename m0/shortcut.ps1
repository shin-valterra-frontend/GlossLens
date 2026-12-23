# Puts the app on the desktop. Safe to run again.
$d = Join-Path (Split-Path $PSScriptRoot) 'dist'
$s = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path ([Environment]::GetFolderPath('Desktop')) 'GlossLens.lnk'))
$s.TargetPath = "$d\glosslens.exe"; $s.WorkingDirectory = $d; $s.IconLocation = "$d\assets\glosslens.ico"; $s.Save(); "$($s.FullName) -> $($s.TargetPath)"
Remove-Item (Join-Path ([Environment]::GetFolderPath('Desktop')) 'Kinh Dich.lnk') -ErrorAction SilentlyContinue   # the app's earlier name
