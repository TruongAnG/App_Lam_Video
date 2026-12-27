# Thử bộ cài trên Windows thật như một người dùng: cài, mở, gõ tiếng Việt, làm rồi lưu video, tự cập nhật, gỡ sạch.
#   pwsh .github/thu.ps1 <thư mục chứa bộ cài> <thư mục ghi kết quả> <tệp cong_cu.exe>
param([string]$Ban, [string]$Ra, [string]$CongCu)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$Ban = (Resolve-Path $Ban).Path
$null = New-Item -ItemType Directory -Force $Ra
$Ra = (Resolve-Path $Ra).Path
$CongCu = (Resolve-Path $CongCu).Path
$App = "$env:LOCALAPPDATA\Programs\XuongVideo"
$Exe = "$App\Xuong-video.exe"
$DuLieu = "$env:LOCALAPPDATA\XuongVideo"
$So = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\XuongVideo'
$LoiTat = 'Programs', 'Desktop' | ForEach-Object { "$([Environment]::GetFolderPath($_))\Xưởng video.lnk" }
$Hong = [Collections.Generic.List[string]]::new()
$Tom = [Collections.Generic.List[string]]::new()

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices; using System.Threading;
public static class Tay {
  [StructLayout(LayoutKind.Sequential)] public struct R { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] public struct P { public int x, y; }
  [StructLayout(LayoutKind.Sequential)] struct K { public ushort vk, scan; public uint co, luc; public IntPtr them; }
  [StructLayout(LayoutKind.Explicit, Size = 40)] struct I { [FieldOffset(0)] public uint loai; [FieldOffset(8)] public K k; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, I[] i, int co);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, uint d, IntPtr e);
  [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out R r);
  [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h, ref P p);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  static void Gui(ushort vk, ushort scan, uint co) {
    var i = new I { loai = 1, k = new K { vk = vk, scan = scan, co = co } };
    if (SendInput(1, new[] { i }, 40) != 1) throw new Exception("SendInput hỏng");
  }
  // bộ gõ như Unikey gửi thẳng chữ đã có dấu, và xoá chữ cũ bằng phím Backspace
  public static void Chu(string s) { foreach (var c in s) { Gui(0, c, 4); Gui(0, c, 6); Thread.Sleep(15); } }
  public static void Phim(ushort vk) { Gui(vk, 0, 0); Gui(vk, 0, 2); Thread.Sleep(15); }
  public static void Bam(IntPtr h, int x, int y) {
    var p = new P { x = x, y = y }; ClientToScreen(h, ref p); SetCursorPos(p.x, p.y); Thread.Sleep(80);
    mouse_event(2, 0, 0, 0, IntPtr.Zero); Thread.Sleep(40); mouse_event(4, 0, 0, 0, IntPtr.Zero); Thread.Sleep(150);
  }
  public static string Co(IntPtr h) { R r; GetClientRect(h, out r); return r.r + "x" + r.b; }
}
'@

function Buoc([string]$Ten, [scriptblock]$Viec) {
    Write-Host "::group::$Ten"
    $t = Get-Date
    try { & $Viec; $kq = 'được' } catch {
        $kq = "HỎNG: $($_.Exception.Message)"
        $Hong.Add("${Ten}: $($_.Exception.Message)")
        Write-Host $_.ScriptStackTrace
        try { Chup "loi_$($Hong.Count)" } catch {}
    }
    Write-Host '::endgroup::'
    $d = '{0}: {1} ({2:n0} giây)' -f $Ten, $kq, ((Get-Date) - $t).TotalSeconds
    Write-Host $d
    $Tom.Add("- $d")
}
function Dung([bool]$Co, [string]$Cau) { if (-not $Co) { throw $Cau } }
function Chup([string]$Ten) {
    $k = [Windows.Forms.SystemInformation]::VirtualScreen
    $a = [Drawing.Bitmap]::new($k.Width, $k.Height)
    [Drawing.Graphics]::FromImage($a).CopyFromScreen($k.Location, [Drawing.Point]::Empty, $k.Size)
    $a.Save("$Ra\man_hinh_$Ten.png")
}
function Mo([string]$Tep, [string[]]$Dan, [string]$Ghi) {
    $x = @{ FilePath = $Tep; PassThru = $true }
    if ($Dan) { $x.ArgumentList = $Dan }
    if ($Ghi) { $x.RedirectStandardOutput = "$Ra\$Ghi.txt"; $x.RedirectStandardError = "$Ra\$Ghi.loi.txt" }
    $p = Start-Process @x
    $null = $p.Handle
    $p
}
function Cho_Xong($P, [int]$Giay) {
    if (-not $P.WaitForExit($Giay * 1000)) { $P.Kill(); throw "chạy quá $Giay giây" }
    $P.ExitCode
}
function Cho_Toi([string]$Gi, [int]$Giay, [scriptblock]$Dk) {
    $t = Get-Date
    while (-not (& $Dk)) {
        if (((Get-Date) - $t).TotalSeconds -gt $Giay) { throw "chờ quá $Giay giây: $Gi" }
        Start-Sleep -Milliseconds 300
    }
    ((Get-Date) - $t).TotalSeconds
}
function Cua_So([int]$Giay = 40) {
    $null = Cho_Toi 'cửa sổ app' $Giay { (Get-Process Xuong-video -ErrorAction Ignore | Where-Object MainWindowHandle -ne 0) }
    Get-Process Xuong-video | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1
}
function Dong_App($P) {
    $null = $P.CloseMainWindow()
    if (-not $P.WaitForExit(20000)) { $P.Kill(); throw 'bấm dấu X mà app không tắt' }
}

$May = Get-CimInstance Win32_Processor | Select-Object -First 1
$Ram = (Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB
$Win = (Get-CimInstance Win32_OperatingSystem).Caption
$Tom.Add("Máy: $Win, $($May.Name.Trim()), $($May.NumberOfLogicalProcessors) luồng, $([math]::Round($Ram, 1)) GB RAM")
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force; Start-Sleep 2 } catch { Write-Host "không đổi được độ phân giải: $_" }
$k = [Windows.Forms.SystemInformation]::VirtualScreen
$Tom.Add("Màn hình: $($k.Width)x$($k.Height)")
# máy chủ của GitHub chạy Windows Server, có thể thiếu phần phim ảnh mà Windows 10 và 11 luôn có sẵn
if (Test-Path "$env:SystemRoot\System32\mfreadwrite.dll") { $Tom.Add('Phần phim ảnh của Windows: có sẵn') }
else { $Tom.Add("Phần phim ảnh của Windows: phải cài thêm, $((Install-WindowsFeature Server-Media-Foundation).ExitCode)") }
Write-Host ($Tom -join "`n")

Buoc 'Cài không hỏi' {
    $t = Get-Date
    $m = Cho_Xong (Mo "$Ban\Cai-Xuong-video.exe" '--im', '--khong-mo' 'cai') 300
    Dung ($m -eq 0) "mã thoát $m. $(Get-Content "$Ra\cai.loi.txt" -Raw -ErrorAction Ignore)"
    $Tom.Add("Cài mất $([math]::Round(((Get-Date) - $t).TotalSeconds, 1)) giây")
    foreach ($f in $Exe, "$App\goi.json", "$App\Giay-phep.txt", "$App\kho\giong\muc_luc.json") { Dung (Test-Path $f) "thiếu $f" }
    foreach ($l in $LoiTat) {
        Dung (Test-Path $l) "thiếu lối tắt $l"
        Dung ((New-Object -ComObject WScript.Shell).CreateShortcut($l).TargetPath -eq $Exe) "lối tắt $l trỏ sai chỗ"
    }
    $s = Get-ItemProperty $So
    Write-Host ($s | Select-Object DisplayName, DisplayVersion, UninstallString, EstimatedSize | Out-String)
    Dung ($s.DisplayName -eq 'Xưởng video') "tên trong Windows là «$($s.DisplayName)»"
    $nang = (Get-ChildItem $App -Recurse -File | Measure-Object Length -Sum).Sum / 1MB
    $Tom.Add("App cài xong nặng $([math]::Round($nang)) MB")
}
Buoc 'Cửa sổ của bộ cài' {
    $p = Mo "$Ban\Cai-Xuong-video.exe"
    $null = Cho_Toi 'cửa sổ bộ cài' 40 { $p.Refresh(); $p.MainWindowHandle -ne 0 }
    Start-Sleep 3
    Chup 'bo_cai'
    Dong_App $p
}
Buoc 'App tự đo và tự làm video' {
    $m = Cho_Xong (Mo $Exe "--thu=$Ra\do", '--thu-ai' 'do') 2800
    Get-Content "$Ra\do.txt" -Encoding utf8 -ErrorAction Ignore | ForEach-Object { Write-Host $_ }
    Dung ($m -eq 0) "mã thoát $m. $(Get-Content "$Ra\do.loi.txt" -Raw -Encoding utf8 -ErrorAction Ignore)"
}
Buoc 'Gõ tiếng Việt' {
    $null = Mo $Exe
    $p = Cua_So
    Start-Sleep 8
    $h = $p.MainWindowHandle
    $null = [Tay]::ShowWindow($h, 9)
    $null = [Tay]::SetForegroundWindow($h)
    Write-Host "vùng vẽ $([Tay]::Co($h)), đang ở trên cùng: $([Tay]::GetForegroundWindow() -eq $h)"
    [Tay]::Bam($h, 200, 200)
    # gõ Telex qua bộ gõ: «vif sao» thành «vì sao», «meof» thành «mèo»
    [Tay]::Chu('vi'); [Tay]::Phim(8); [Tay]::Chu('ì'); [Tay]::Phim(32)
    [Tay]::Chu('sao'); [Tay]::Phim(32)
    [Tay]::Chu('meo'); [Tay]::Phim(8); [Tay]::Phim(8); [Tay]::Chu('èo'); [Tay]::Phim(32)
    [Tay]::Chu('thích hộp giấy ấm')
    Start-Sleep 2
    Chup 'go_tieng_viet'
    Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
    $goc = [Windows.Automation.AutomationElement]::FromHandle($h)
    $dk = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::Edit)
    $co = foreach ($o in $goc.FindAll('Descendants', $dk)) {
        $v = $null
        if ($o.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern, [ref]$v)) { $v.Current.Value }
    }
    Write-Host "các ô chữ: $($co -join ' | ')"
    Dong_App $p
    Dung ($co -contains 'vì sao mèo thích hộp giấy ấm') 'chữ gõ vào không đúng'
}
Buoc 'Tự cập nhật' {
    # bản mới giả: tệp chạy khác đi một byte, mang số bản 9.9.9, đặt trên một trang tải về ngay trong máy này
    $web = "$env:RUNNER_TEMP\trang_tai"
    $null = New-Item -ItemType Directory -Force "$web\moi", "$web\releases\latest\download", "$web\releases\download"
    $b = [IO.File]::ReadAllBytes($Exe)
    [IO.File]::WriteAllBytes("$web\moi.exe", $b + [byte]0)
    & $CongCu dong_goi "$web\moi.exe" "$web\releases\download\v9.9.9" 9.9.9
    Dung ($LASTEXITCODE -eq 0) 'không gói được bản mới giả'
    Copy-Item "$web\releases\download\v9.9.9\ban.json" "$web\releases\latest\download\"
    $mc = Start-Process python -ArgumentList '-m', 'http.server', '47900', '--bind', '127.0.0.1', '--directory', $web -PassThru -WindowStyle Hidden
    $env:XUONG_VIDEO_TRANG_TAI = 'http://127.0.0.1:47900'
    try {
        $null = Mo $Exe
        $p = Cua_So
        $x = Cho_Toi 'tải bản mới' 120 { Test-Path "$App\moi\goi.json" }
        Write-Host "bản mới nằm chờ sau $x giây"
        Start-Sleep 2
        Chup 'co_ban_moi'
        Dung ((Get-Content "$App\goi.json" -Raw) -notmatch '9\.9\.9') 'chưa mở lại mà đã đổi bản'
        Dong_App $p
        $t = Get-Date
        $null = Mo $Exe
        $null = Cho_Toi 'đổi sang bản mới' 60 { (Get-Content "$App\goi.json" -Raw) -match '9\.9\.9' }
        $p = Cua_So
        Write-Host "mở lại bằng bản mới mất $([math]::Round(((Get-Date) - $t).TotalSeconds, 1)) giây"
        Start-Sleep 6
        Chup 'vua_len_ban_moi'
        Dung ((Get-Item $Exe).Length -eq $b.Length + 1) 'tệp chạy chưa được thay'
        Dung ((Get-ItemProperty $So).DisplayVersion -eq '9.9.9') 'Windows vẫn ghi số bản cũ'
        Dong_App $p
        Dung (-not (Test-Path "$App\moi")) 'còn sót thư mục moi'
    } finally { Stop-Process $mc -ErrorAction Ignore; $env:XUONG_VIDEO_TRANG_TAI = '' }
}
Buoc 'Cửa sổ gỡ app' {
    $p = Mo $Exe '--go'
    $null = Cho_Toi 'cửa sổ gỡ app' 40 { $p.Refresh(); $p.MainWindowHandle -ne 0 }
    Start-Sleep 3
    Chup 'go_app'
    Dong_App $p
    Dung (Test-Path $Exe) 'chưa bấm gỡ mà app đã mất'
}
Buoc 'Gỡ sạch' {
    $video = "$([Environment]::GetFolderPath('MyVideos'))\Xưởng video"
    $so = (Get-ChildItem $video -File -ErrorAction Ignore).Count
    $lenh = (Get-ItemProperty $So).QuietUninstallString
    Write-Host $lenh
    Dung ($lenh -match '^"(.+)" (.+)$') 'câu lệnh gỡ sai dạng'
    $m = Cho_Xong (Mo $Matches[1] $Matches[2].Split(' ') 'go') 60
    Dung ($m -eq 0) "mã thoát $m. $(Get-Content "$Ra\go.loi.txt" -Raw -Encoding utf8 -ErrorAction Ignore)"
    Start-Sleep 8
    $con = @($App, $DuLieu) + $LoiTat | Where-Object { Test-Path $_ }
    Dung (-not $con) "còn sót: $($con -join ', ')"
    Dung (-not (Test-Path $So)) 'còn mục trong danh sách ứng dụng của Windows'
    $tam = Get-ChildItem $env:TEMP -Filter 'xuong-video-go-*' -ErrorAction Ignore
    Dung (-not $tam) "còn tệp tạm $($tam.Name)"
    Dung ((Get-ChildItem $video -File).Count -eq $so) 'video đã xuất bị mất'
    # tìm khắp thư mục của người dùng xem còn gì mang tên app
    $sot = Get-ChildItem $env:LOCALAPPDATA, $env:APPDATA -Recurse -Force -ErrorAction Ignore |
        Where-Object { $_.Name -match 'xuong.?video|Xưởng' -and $_.FullName -notlike "$Ra*" }
    $Tom.Add("Sau khi gỡ còn: $(if ($sot) { ($sot.FullName | Select-Object -First 8) -join ', ' } else { 'không còn gì' })")
}

$t = $Tom -join "`n"
if ($Hong.Count) { $t += "`n`n**Chỗ hỏng:**`n" + (($Hong | ForEach-Object { "- $_" }) -join "`n") }
$t | Set-Content "$Ra\tom_tat.md" -Encoding utf8
Write-Host $t
if ($env:GITHUB_STEP_SUMMARY) { $t | Add-Content $env:GITHUB_STEP_SUMMARY -Encoding utf8 }
if ($Hong.Count) { exit 1 }
