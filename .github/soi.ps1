# Tạm dùng: tìm chỗ vẽ chậm trên máy không có card đồ hoạ
param([string]$Ban, [string]$Do)
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$Do = (Resolve-Path $Do).Path
$Exe = "$env:LOCALAPPDATA\Programs\XuongVideo\Xuong-video.exe"
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force; Start-Sleep 2 } catch {}
Write-Host '::group::từng cách đặt'
& $Do | ForEach-Object { Write-Host $_ }
Write-Host '::endgroup::'
$p = Start-Process $Do giu -PassThru -NoNewWindow
Start-Sleep 3
Write-Host '::group::soi cửa sổ thử'
& $Do soi $p.Id 2 | ForEach-Object { Write-Host $_ }
Write-Host '::endgroup::'
$null = $p.WaitForExit(20000)
Start-Process "$Ban\Cai-Xuong-video.exe" '--im', '--khong-mo' -Wait
$p = Start-Process $Exe -PassThru
Start-Sleep 9
Write-Host '::group::soi app để yên'
& $Do soi $p.Id 6 | ForEach-Object { Write-Host $_ }
Write-Host '::endgroup::'
$cdb = 'C:\Program Files (x86)\Windows Kits\10\Debuggers\x64\cdb.exe'
if (Test-Path $cdb) {
    foreach ($i in 1..3) {
        Write-Host "::group::ngăn xếp $i"
        & $cdb -pv -p $p.Id -y "srv*$env:RUNNER_TEMP\sym*https://msdl.microsoft.com/download/symbols" -c '~*k 24;qd' | Select-Object -First 420 | ForEach-Object { Write-Host $_ }
        Write-Host '::endgroup::'
    }
} else { Write-Host 'máy này không có cdb' }
Get-Counter '\Process(*)\% Processor Time' -SampleInterval 2 | ForEach-Object CounterSamples | Sort-Object CookedValue -Descending | Select-Object -First 8 | ForEach-Object { Write-Host "$($_.InstanceName): $([math]::Round($_.CookedValue))%" }
Stop-Process $p
Start-Sleep 1
Start-Process $Exe '--go', '--im' -Wait
Start-Sleep 3
Write-Host "gỡ xong, còn thư mục: $(Test-Path (Split-Path $Exe))"
