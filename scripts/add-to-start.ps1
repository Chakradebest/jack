# Puts Jack in the Start menu, so Windows search finds it.
$app = Resolve-Path "$PSScriptRoot\..\versions\Jack app\Jack.exe"
$link = (New-Object -ComObject WScript.Shell).CreateShortcut("$([Environment]::GetFolderPath('Programs'))\Jack.lnk")
$link.TargetPath = $app.Path
$link.WorkingDirectory = Split-Path $app.Path
$link.Description = 'Your on-screen teacher'
$link.Save()
Start-Process explorer.exe $link.FullName
Get-Item $link.FullName | Select-Object FullName, Length
