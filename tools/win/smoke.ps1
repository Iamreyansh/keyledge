# Starts the built app and checks that it runs, saves what is copied, and skips what password managers mark as private.
param([string]$Exe)
$ErrorActionPreference = 'Stop'
$bad = 0
function Check($name, $ok) { if ($ok) { "PASS $name" } else { "FAIL $name"; $script:bad = 1 } }
$data = "$env:APPDATA\io.github.iamreyansh.keyledge"; $copied = "$env:LOCALAPPDATA\io.github.iamreyansh.keyledge\board\copied.json"
New-Item -ItemType Directory -Force $data | Out-Null
[IO.File]::WriteAllText("$data\store.json", '{"welcomed":true,"prefs":{"sound":0}}')
$p = Start-Process $Exe -PassThru
$deck = $false
foreach ($i in 1..40) { Start-Sleep -Milliseconds 500; if ((Get-Content "$data\store.json" -Raw) -match '"decks"') { $deck = $true; break } }
Check 'first deck is made' $deck
Start-Sleep 2
Set-Clipboard 'copied by the test'
Start-Sleep 2
Check 'copied text is saved' ((Test-Path $copied) -and (Get-Content $copied -Raw).Contains('copied by the test'))
Add-Type -AssemblyName System.Windows.Forms
$d = New-Object Windows.Forms.DataObject
$d.SetText('secret-pass')
$d.SetData('ExcludeClipboardContentFromMonitorProcessing', (New-Object IO.MemoryStream (, [byte[]](1, 0, 0, 0))))
[Windows.Forms.Clipboard]::SetDataObject($d, $true, 10, 100)
Start-Sleep 2
Check 'password managers are skipped' (-not ((Test-Path $copied) -and (Get-Content $copied -Raw).Contains('secret-pass')))
Set-Clipboard 'second copy'
Start-Sleep 2
Check 'saving goes on afterwards' ((Test-Path $copied) -and (Get-Content $copied -Raw).Contains('second copy'))
Check 'still running' (-not $p.HasExited)
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
exit $bad
