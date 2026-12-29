# Thử bộ cài trên Windows thật như một người dùng: cài, mở, gõ tiếng Việt, làm rồi lưu video, chọn thư mục lưu,
# tự cập nhật, chuyển app sang ổ khác, gỡ sạch.
#   pwsh .github/thu.ps1 <thư mục chứa bộ cài> <thư mục ghi kết quả> <tệp cong_cu.exe>
param([string]$Ban, [string]$Ra, [string]$CongCu)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$Ban = (Resolve-Path $Ban).Path
$null = New-Item -ItemType Directory -Force $Ra
$Ra = (Resolve-Path $Ra).Path
$CongCu = (Resolve-Path $CongCu).Path
$MacDinh = "$env:LOCALAPPDATA\Programs\XuongVideo"
$App = $MacDinh
$Exe = "$App\Xuong-video.exe"
$DuLieu = "$env:LOCALAPPDATA\XuongVideo"
$So = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\XuongVideo'
# ổ thứ hai của máy, máy chỉ có một ổ thì dùng luôn ổ của Windows
$OKia = if (Test-Path 'D:\') { 'D:' } else { $env:SystemDrive }
# thư mục lưu video người dùng tự chọn, trong đó có sẵn phim của họ
$Phim = "$OKia\Video của tôi"
# thư mục họ tạo ngay trong chỗ cài app: cập nhật, chuyển chỗ hay gỡ app đều không được đụng tới
$CanhApp = "$MacDinh\Phim cạnh app"
$LoiTat = 'Programs', 'Desktop' | ForEach-Object { "$([Environment]::GetFolderPath($_))\Xưởng video.lnk" }
$Hong = [Collections.Generic.List[string]]::new()
$Tom = [Collections.Generic.List[string]]::new()

Add-Type -AssemblyName System.Windows.Forms, System.Drawing, UIAutomationClient, UIAutomationTypes
Add-Type @'
using System; using System.Runtime.InteropServices; using System.Threading;
public static class Tay {
  [StructLayout(LayoutKind.Sequential)] public struct R { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] struct K { public ushort vk, scan; public uint co, luc; public IntPtr them; }
  [StructLayout(LayoutKind.Explicit, Size = 40)] struct I { [FieldOffset(0)] public uint loai; [FieldOffset(8)] public K k; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, I[] i, int co);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, uint d, IntPtr e);
  [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  delegate bool Moi(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(Moi f, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint so);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern int GetWindowTextLengthW(IntPtr h);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  // cửa sổ có tên của một chương trình; thư viện cửa sổ còn có một cửa sổ ngầm không tên, phải bỏ qua
  public static IntPtr CuaSo(int so) {
    var ra = IntPtr.Zero;
    EnumWindows((h, l) => {
      uint p; GetWindowThreadProcessId(h, out p);
      if (p != so || !IsWindowVisible(h) || GetWindowTextLengthW(h) == 0) return true;
      ra = h; return false;
    }, IntPtr.Zero);
    return ra;
  }
  [DllImport("user32.dll")] static extern IntPtr GetDlgItem(IntPtr h, int ma);
  // bấm một nút trong hộp thoại của Windows theo mã của nó; 1 là nút đồng ý
  public static bool BamNut(IntPtr hop, int ma) {
    var n = GetDlgItem(hop, ma);
    return n != IntPtr.Zero && PostMessageW(n, 0xF5, IntPtr.Zero, IntPtr.Zero);
  }
  // như bấm dấu X ở góc cửa sổ
  public static bool BamX(IntPtr h) { return PostMessageW(h, 0x112, (IntPtr)0xF060, IntPtr.Zero); }
  static void Gui(ushort vk, ushort scan, uint co) {
    var i = new I { loai = 1, k = new K { vk = vk, scan = scan, co = co } };
    if (SendInput(1, new[] { i }, 40) != 1) throw new Exception("SendInput hỏng");
  }
  // bộ gõ như Unikey gửi thẳng chữ đã có dấu, và xoá chữ cũ bằng phím Backspace
  public static void Chu(string s) { foreach (var c in s) { Gui(0, c, 4); Gui(0, c, 6); Thread.Sleep(15); } }
  public static void Phim(ushort vk) { Gui(vk, 0, 0); Gui(vk, 0, 2); Thread.Sleep(15); }
  public static void Bam(int x, int y) {
    SetCursorPos(x, y); Thread.Sleep(80);
    mouse_event(2, 0, 0, 0, IntPtr.Zero); Thread.Sleep(40); mouse_event(4, 0, 0, 0, IntPtr.Zero); Thread.Sleep(150);
  }
  public static string Co(IntPtr h) { R r; GetClientRect(h, out r); return r.r + "x" + r.b; }
  [StructLayout(LayoutKind.Sequential)] struct P { public int x, y; }
  [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h, ref P p);
  [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr h);
  [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr h, IntPtr dc);
  [DllImport("gdi32.dll")] static extern uint GetPixel(IntPtr dc, int x, int y);
  // màu đang hiện trên màn hình ở một chỗ của cửa sổ, viết kiểu RRGGBB
  public static string Mau(IntPtr h, int x, int y) {
    var p = new P { x = x, y = y }; ClientToScreen(h, ref p);
    var dc = GetDC(IntPtr.Zero); var c = GetPixel(dc, p.x, p.y); ReleaseDC(IntPtr.Zero, dc);
    return ((c & 255) << 16 | (c & 0xff00) | (c >> 16 & 255)).ToString("X6");
  }
}
'@

function Buoc([string]$Ten, [scriptblock]$Viec) {
    Write-Host "::group::$Ten"
    # buông mọi tay nắm tới các lần chạy trước, còn giữ thì Windows chưa cho xoá tệp chạy
    [GC]::Collect(); [GC]::WaitForPendingFinalizers()
    $t = Get-Date
    try { & $Viec; $kq = 'được' } catch {
        $kq = "HỎNG: $($_.Exception.Message)"
        $Hong.Add("${Ten}: $($_.Exception.Message)")
        Write-Host $_.ScriptStackTrace
        try { Chup "loi_$($Hong.Count)" } catch {}
        # app còn mở thì bước sau hỏng theo
        Get-Process Xuong-video, Cai-Xuong-video -ErrorAction Ignore | Stop-Process -Force -ErrorAction Ignore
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
    # còn giữ tay nắm thì Windows chưa cho xoá tệp chạy
    $P.Dispose()
}
function Cho_Toi([string]$Gi, [int]$Giay, [scriptblock]$Dk) {
    $t = Get-Date
    while (-not (& $Dk)) {
        if (((Get-Date) - $t).TotalSeconds -gt $Giay) { throw "chờ quá $Giay giây: $Gi" }
        Start-Sleep -Milliseconds 300
    }
    ((Get-Date) - $t).TotalSeconds
}
# chờ cửa sổ hiện ra, trả về chương trình kèm cửa sổ của nó
function Cua_So([string]$Ten = 'Xuong-video') {
    $script:thay = $null
    $null = Cho_Toi 'cửa sổ hiện ra' 40 {
        $script:thay = Get-Process $Ten -ErrorAction Ignore | ForEach-Object {
            $h = [Tay]::CuaSo($_.Id)
            if ($h -ne [IntPtr]::Zero) { [pscustomobject]@{ P = $_; H = $h } }
        } | Select-Object -First 1
        $script:thay
    }
    $script:thay
}
function Dong_App($C) {
    $null = $C.P.Handle
    $t = Get-Date
    Dung ([Tay]::BamX($C.H)) 'không bấm được dấu X'
    if (-not $C.P.WaitForExit(20000)) {
        Write-Host "còn đáp lại: $($C.P.Responding), cửa sổ: $([Tay]::CuaSo($C.P.Id))"
        $C.P.Kill()
        throw 'bấm dấu X mà app không tắt'
    }
    Write-Host "bấm X, tắt sau $([math]::Round(((Get-Date) - $t).TotalSeconds, 1)) giây"
}
# một nút hay ô chữ trên cửa sổ, tìm như trình đọc màn hình: theo tên, hoặc theo mã trong hộp thoại của Windows
function Tim($H, [string]$Ten, [string[]]$Ma) {
    $t = [Windows.Automation.AutomationElement]
    $dk = if ($Ma) { $Ma | ForEach-Object { [Windows.Automation.PropertyCondition]::new($t::AutomationIdProperty, $_) } }
    else { [Windows.Automation.PropertyCondition]::new($t::NameProperty, $Ten) }
    foreach ($d in $dk) {
        # cửa sổ đang mở ra hay đang đóng lại thì chưa đọc được
        try { $x = $t::FromHandle($H).FindFirst('Descendants', $d) } catch { $x = $null }
        if ($x) { return $x }
    }
}
# kể những gì đang hiện trên cửa sổ, để đọc được ngay trong nhật ký
function Ke($H) {
    try { $ds = [Windows.Automation.AutomationElement]::FromHandle($H).FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition) }
    catch { Write-Host "  không đọc được cửa sổ: $_"; return }
    foreach ($x in @($ds) | Select-Object -First 70) {
        try { $y = $x.Current } catch { continue }
        Write-Host "  $($y.ControlType.ProgrammaticName -replace '^ControlType\.') mã «$($y.AutomationId)» lớp «$($y.ClassName)» tên «$($y.Name)» $(if (-not $y.IsEnabled) { '(mờ)' })"
    }
}
function Bam_Vao($H, [string]$Ten, [string[]]$Ma) {
    $script:nut = $null
    $null = Cho_Toi "nút «$Ten$Ma»" 20 { $script:nut = Tim $H $Ten $Ma; $script:nut -and $script:nut.Current.IsEnabled }
    $k = $script:nut.Current.BoundingRectangle
    [Tay]::Bam([int]($k.X + $k.Width / 2), [int]($k.Y + $k.Height / 2))
}
# bấm nút chọn thư mục rồi chỉ hộp thoại của Windows tới thư mục đó; xong thì cửa sổ phải hiện `$Mong`
function Chon_Thu_Muc($C, [string]$Nut, [string]$ThuMuc, [string]$Mong) {
    $o_ten = '1152', '1148'
    foreach ($cach in 'gõ phím', 'đặt chữ', 'gõ phím') {
        $null = [Tay]::SetForegroundWindow($C.H)
        Bam_Vao $C.H $Nut
        $script:hop = [IntPtr]::Zero
        $null = Cho_Toi 'hộp chọn thư mục' 30 {
            $script:hop = [Tay]::CuaSo($C.P.Id)
            $script:hop -ne $C.H -and $script:hop -ne [IntPtr]::Zero -and (Tim $script:hop '' $o_ten)
        }
        Start-Sleep 1
        Bam_Vao $script:hop '' $o_ten
        $v = $null
        $null = (Tim $script:hop '' $o_ten).TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern, [ref]$v)
        if ($v) { Write-Host "ô thư mục đang có «$($v.Current.Value)»"; $v.SetValue($(if ($cach -eq 'đặt chữ') { $ThuMuc } else { '' })) }
        if ($cach -eq 'gõ phím') { [Tay]::Chu($ThuMuc) }
        Start-Sleep 1
        if ($v) { Write-Host "$cach xong, ô thư mục có «$($v.Current.Value)»" }
        Chup "hop_thu_muc_$($ThuMuc.Substring(0, 1))"
        # bấm lần đầu có khi chỉ đi vào thư mục đó, bấm lần nữa mới là chọn; nút không ăn thì gõ Enter
        foreach ($lan in 1..6) {
            $script:hop = [Tay]::CuaSo($C.P.Id)
            if ($script:hop -eq $C.H) { break }
            if ($lan % 3 -eq 0) { [Tay]::Phim(13); Write-Host "lần ${lan}: gõ Enter" }
            else { Write-Host "lần ${lan}: bấm nút chọn, $([Tay]::BamNut($script:hop, 1))" }
            Start-Sleep 2
        }
        if ([Tay]::CuaSo($C.P.Id) -ne $C.H) { Ke $script:hop; throw 'hộp chọn thư mục không đóng' }
        try { $null = Cho_Toi 'đường dẫn mới' 10 { Tim $C.H $Mong }; Start-Sleep 1; Ke $C.H; return }
        catch { Write-Host "chọn bằng cách $cach chưa được"; Ke $C.H }
    }
    throw "không chọn được $ThuMuc"
}
function Chon_Cho($C, [string]$ThuMuc) { Chon_Thu_Muc $C 'Chọn chỗ khác' $ThuMuc "Cài vào $ThuMuc\XuongVideo" }
# app nằm đúng chỗ, lối tắt và danh sách ứng dụng của Windows đều trỏ về đó
function Dung_Cho([string]$Cho) {
    foreach ($f in 'Xuong-video.exe', 'goi.json', 'Giay-phep.txt', 'kho\giong\muc_luc.json') { Dung (Test-Path "$Cho\$f") "thiếu $Cho\$f" }
    foreach ($l in $LoiTat) {
        Dung (Test-Path $l) "thiếu lối tắt $l"
        # WScript.Shell không đọc được tệp mang tên tiếng Việt, nên hỏi thẳng Explorer
        $toi = (New-Object -ComObject Shell.Application).NameSpace((Split-Path $l)).ParseName((Split-Path $l -Leaf)).GetLink.Path
        Dung ($toi -eq "$Cho\Xuong-video.exe") "lối tắt $l trỏ tới «$toi»"
    }
    $s = Get-ItemProperty $So
    Write-Host ($s | Select-Object DisplayName, DisplayVersion, InstallLocation, UninstallString, EstimatedSize | Out-String)
    Dung ($s.DisplayName -eq 'Xưởng video') "tên trong Windows là «$($s.DisplayName)»"
    Dung ($s.InstallLocation -eq $Cho) "Windows ghi app nằm ở «$($s.InstallLocation)»"
}

# nút «Lưu video» màu xanh ở góc phải và nền trắng của cột trái: cửa sổ trống trơn thì không có hai màu này
function Du_Hinh($C) {
    $null = [Tay]::SetForegroundWindow($C.H)
    $m = [Tay]::Mau($C.H, 1319, 31), [Tay]::Mau($C.H, 8, 140)
    Write-Host "màu nút và nền: $($m -join ', ')"
    Dung (($m -join ',') -match '^0[D-F]6[9-B]4[B-D],F[D-F]F[D-F]F[D-F]$') "cửa sổ vẽ thiếu, thấy màu $($m -join ', ')"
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
    Dung_Cho $App
    $nang = (Get-ChildItem $App -Recurse -File | Measure-Object Length -Sum).Sum / 1MB
    $Tom.Add("App cài xong nặng $([math]::Round($nang)) MB")
}
Buoc 'Windows Defender quét' {
    $mp = "$env:ProgramFiles\Windows Defender\MpCmdRun.exe"
    if (-not (Test-Path $mp)) { $Tom.Add('Windows Defender: máy này không có nên chưa quét'); return }
    # lấy mẫu vi-rút mới nhất, không được thì quét bằng mẫu có sẵn
    $p = Mo $mp '-SignatureUpdate' 'mau_vi_rut'
    if (-not $p.WaitForExit(150000)) { $p.Kill() }
    Get-Content "$Ra\mau_vi_rut.txt" -ErrorAction Ignore | ForEach-Object { Write-Host $_ }
    foreach ($x in "$Ban\Cai-Xuong-video.exe", $App) {
        $kq = & $mp -Scan -ScanType 3 -File $x -DisableRemediation | Out-String
        Write-Host $kq
        Dung ($kq -notmatch 'found \d+ threat') "Defender báo động với $x"
        $Tom.Add("Windows Defender quét $(Split-Path $x -Leaf): $(if ($kq -match 'found no threats') { 'không thấy gì' } else { 'không quét được' })")
    }
}
Buoc 'Cửa sổ của bộ cài' {
    $null = Mo "$Ban\Cai-Xuong-video.exe"
    $c = Cua_So 'Cai-Xuong-video'
    Start-Sleep 3
    Chup 'bo_cai'
    Dong_App $c
}
Buoc 'App tự đo và tự làm video' {
    $m = Cho_Xong (Mo $Exe "--thu=$Ra\do", '--thu-ai' 'do') 2800
    Get-Content "$Ra\do.txt" -Encoding utf8 -ErrorAction Ignore | ForEach-Object { Write-Host $_ }
    Dung ($m -eq 0) "mã thoát $m. $(Get-Content "$Ra\do.loi.txt" -Raw -Encoding utf8 -ErrorAction Ignore)"
}
Buoc 'Gõ tiếng Việt' {
    # mở bằng lối tắt trên màn hình chính, như người dùng
    Invoke-Item -LiteralPath $LoiTat[1]
    $c = Cua_So
    Start-Sleep 8
    $h = $c.H
    $null = [Tay]::ShowWindow($h, 9)
    $null = [Tay]::SetForegroundWindow($h)
    Write-Host "vùng vẽ $([Tay]::Co($h)), đang ở trên cùng: $([Tay]::GetForegroundWindow() -eq $h)"
    $goc = [Windows.Automation.AutomationElement]::FromHandle($h)
    $o_chu = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::Edit)
    # ô đầu là tên video, ô kế là chỗ gõ đề tài
    $null = Cho_Toi 'ô gõ đề tài' 30 { $script:cac_o = @($goc.FindAll('Descendants', $o_chu)); $script:cac_o.Count -ge 2 }
    foreach ($o in $script:cac_o) { Write-Host "ô «$($o.Current.Name)» ở $($o.Current.BoundingRectangle)" }
    $k = $script:cac_o[1].Current.BoundingRectangle
    [Tay]::Bam([int]($k.X + $k.Width / 2), [int]($k.Y + $k.Height / 2))
    # gõ Telex qua bộ gõ: «vif sao» thành «vì sao», «meof» thành «mèo»
    [Tay]::Chu('vi'); [Tay]::Phim(8); [Tay]::Chu('ì'); [Tay]::Phim(32)
    [Tay]::Chu('sao'); [Tay]::Phim(32)
    [Tay]::Chu('meo'); [Tay]::Phim(8); [Tay]::Phim(8); [Tay]::Chu('èo'); [Tay]::Phim(32)
    [Tay]::Chu('thích hộp giấy ấm')
    Start-Sleep 4
    Chup 'go_tieng_viet'
    $co = foreach ($o in $goc.FindAll('Descendants', $o_chu)) {
        $v = $null
        if ($o.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern, [ref]$v)) { $v.Current.Value }
    }
    Write-Host "các ô chữ: $($co -join ' | ')"
    Dong_App $c
    Dung ($co -contains 'vì sao mèo thích hộp giấy ấm') 'chữ gõ vào không đúng'
}
Buoc 'Vẽ bằng DirectX, đường đi của máy có card' {
    # máy này không có card nên app tự vẽ bằng bộ xử lý, muốn thử đường kia thì phải dặn
    $env:XUONG_VIDEO_VE = 'card'
    try {
        $null = Mo $Exe
        $c = Cua_So
        Start-Sleep 12
        Chup 've_bang_directx'
        Du_Hinh $c
        Dong_App $c
    } finally { Remove-Item Env:XUONG_VIDEO_VE }
}
Buoc 'Thu nhỏ rồi mở lại' {
    $null = Mo $Exe
    $c = Cua_So
    Start-Sleep 6
    Du_Hinh $c
    foreach ($lan in 1, 2) {
        $null = [Tay]::ShowWindow($c.H, 6)
        Start-Sleep 2
        $null = [Tay]::ShowWindow($c.H, 9)
        Start-Sleep -Milliseconds 600
        if ($lan -eq 2) { Chup 'mo_lai_tu_thanh_tac_vu' }
        Du_Hinh $c
    }
    Dong_App $c
}
Buoc 'Mở thêm lần nữa, đóng rồi mở lại ngay' {
    $null = Mo $Exe
    $c = Cua_So
    $m = Cho_Xong (Mo $Exe) 20
    Dung ($m -eq 0) "bản mở thêm thoát với mã $m"
    Dung (@(Get-Process Xuong-video).Count -eq 1) 'hai bản cùng mở'
    Dung ([Tay]::BamX($c.H)) 'không bấm được dấu X'
    $null = Mo $Exe
    Dung ($c.P.WaitForExit(20000)) 'bản cũ không tắt'
    Dong_App (Cua_So)
}
Buoc 'Chọn thư mục lưu video' {
    $null = New-Item -ItemType Directory -Force $Phim, $CanhApp
    Set-Content "$Phim\đám cưới.mp4" 'phim của người dùng'
    $null = Mo $Exe
    $c = Cua_So
    $null = $c.P.Handle
    Start-Sleep 6
    $null = [Tay]::SetForegroundWindow($c.H)
    Bam_Vao $c.H 'Lưu video'
    foreach ($noi in $Phim, $CanhApp) {
        Chon_Thu_Muc $c 'Chọn thư mục' $noi "Lưu vào $noi"
        Chup "chon_noi_luu_$([int]($noi -eq $CanhApp))"
        Bam_Vao $c.H 'HD, xong nhanh hơn'
        Start-Sleep 1
        Bam_Vao $c.H 'Bắt đầu'
        $x = Cho_Toi 'lưu xong video' 300 { (Tim $c.H 'Mở xem') -or (Tim $c.H 'Thử lại') }
        Chup "luu_vao_cho_da_chon_$([int]($noi -eq $CanhApp))"
        if (-not (Tim $c.H 'Mở xem')) { Ke $c.H; throw "lưu video vào «$noi» bị lỗi" }
        $tep = @(Get-ChildItem $noi -File | Where-Object { $_.Name -ne 'đám cưới.mp4' })
        Dung ($tep.Count -eq 1 -and $tep[0].Extension -eq '.mp4' -and $tep[0].Length -gt 200KB) "«$noi» có: $($tep.Name -join ', ')"
        $Tom.Add("Lưu vào thư mục tự chọn: $($tep[0].FullName), $([math]::Round($tep[0].Length / 1MB, 1)) MB, mất $([math]::Round($x)) giây")
        if ($noi -eq $Phim) { Bam_Vao $c.H 'Làm bản khác'; Start-Sleep 1 }
    }
    Dong_App $c
    # đóng rồi mở lại thì app vẫn nhớ
    $null = Mo $Exe
    $c = Cua_So
    Start-Sleep 5
    $null = [Tay]::SetForegroundWindow($c.H)
    Bam_Vao $c.H 'Cài đặt'
    $null = Cho_Toi 'app nhớ thư mục đã chọn' 15 { Tim $c.H "Lưu vào $CanhApp" }
    Start-Sleep 1
    Chup 'cai_dat_noi_luu'
    Ke $c.H
    Dong_App $c
}
function Tu_Cap_Nhat {
    # bản mới giả: tệp chạy khác đi một byte, mang số bản 9.9.9, đặt trên một trang tải về ngay trong máy này
    $web = "$env:RUNNER_TEMP\trang_tai"
    $b = [IO.File]::ReadAllBytes($Exe)
    if (-not (Test-Path "$web\releases\latest\download\ban.json")) {
        $null = New-Item -ItemType Directory -Force "$web\moi", "$web\releases\latest\download", "$web\releases\download"
        [IO.File]::WriteAllBytes("$web\moi.exe", $b + [byte]0)
        & $CongCu dong_goi "$web\moi.exe" "$web\releases\download\v9.9.9" 9.9.9
        Dung ($LASTEXITCODE -eq 0) 'không gói được bản mới giả'
        Copy-Item "$web\releases\download\v9.9.9\ban.json" "$web\releases\latest\download\"
    }
    $mc = Start-Process python -ArgumentList '-m', 'http.server', '47900', '--bind', '127.0.0.1', '--directory', $web -PassThru -WindowStyle Hidden
    $env:XUONG_VIDEO_TRANG_TAI = 'http://127.0.0.1:47900'
    try {
        $null = Mo $Exe
        $c = Cua_So
        $x = Cho_Toi 'tải bản mới' 120 { Test-Path "$App\moi\goi.json" }
        Write-Host "bản mới nằm chờ sau $x giây"
        Start-Sleep 2
        Chup 'co_ban_moi'
        Dung ((Get-Content "$App\goi.json" -Raw) -notmatch '9\.9\.9') 'chưa mở lại mà đã đổi bản'
        Dong_App $c
        $t = Get-Date
        $null = Mo $Exe
        $null = Cho_Toi 'đổi sang bản mới' 60 { (Get-Content "$App\goi.json" -Raw) -match '9\.9\.9' }
        $c = Cua_So
        Write-Host "mở lại bằng bản mới mất $([math]::Round(((Get-Date) - $t).TotalSeconds, 1)) giây"
        Start-Sleep 6
        Chup 'vua_len_ban_moi'
        Dung ((Get-Item $Exe).Length -eq $b.Length + 1) 'tệp chạy chưa được thay'
        Dung ((Get-ItemProperty $So).DisplayVersion -eq '9.9.9') 'Windows vẫn ghi số bản cũ'
        Dong_App $c
        Dung (-not (Test-Path "$App\moi")) 'còn sót thư mục moi'
    } finally { Stop-Process $mc -ErrorAction Ignore; $env:XUONG_VIDEO_TRANG_TAI = '' }
}
Buoc 'Tự cập nhật' {
    Tu_Cap_Nhat
    Dung (Test-Path "$CanhApp\*.mp4") 'cập nhật làm mất video nằm cạnh app'
}
Buoc 'Chọn nơi cài, chuyển app sang ổ khác' {
    $o = $OKia
    $thu_muc = "$o\Phần mềm của tôi"
    $moi = "$thu_muc\XuongVideo"
    $null = New-Item -ItemType Directory -Force $thu_muc
    # AI trong máy phải đi theo app; bước làm video chưa tải nó về thì đặt một tệp cho có
    $ai = "$DuLieu\ai\gemma-4-e2b.gguf"
    if (-not (Test-Path $ai)) {
        $null = New-Item -ItemType Directory -Force "$DuLieu\ai"
        [IO.File]::WriteAllBytes($ai, [byte[]]::new(5MB))
    }
    # ổ kia của máy thử nhỏ, không đủ chỗ cho AI thật thì thay bằng một tệp vừa phải
    $trong = [IO.DriveInfo]::new($o).AvailableFreeSpace
    if ($trong -lt (Get-Item $ai).Length + 1GB) { [IO.File]::WriteAllBytes($ai, [byte[]]::new(300MB)) }
    $nang = (Get-Item $ai).Length
    Write-Host "ổ $o còn $([math]::Round($trong / 1MB)) MB, AI $([math]::Round($nang / 1MB)) MB"
    $null = Mo "$Ban\Cai-Xuong-video.exe"
    $c = Cua_So 'Cai-Xuong-video'
    $null = $c.P.Handle
    $null = Cho_Toi 'bộ cài thấy app đang có' 30 { Tim $c.H "Cài vào $MacDinh" }
    # chỗ của riêng Windows thì bộ cài nói lý do và không cho cài
    Chon_Cho $c $env:ProgramFiles
    Chup 'cho_khong_cai_duoc'
    $n = Tim $c.H 'Cài đặt'
    Dung ($n -and -not $n.Current.IsEnabled) 'chỗ không cài được mà nút Cài đặt vẫn bấm được'
    Dung (-not (Test-Path "$env:ProgramFiles\XuongVideo")) 'chưa cài mà đã tạo thư mục'
    Chon_Cho $c $thu_muc
    Chup 'chon_cho_khac'
    $t = Get-Date
    Bam_Vao $c.H 'Cài đặt'
    Start-Sleep -Milliseconds 1500
    Chup 'dang_chuyen'
    Dung ($c.P.WaitForExit(400000)) 'cài mãi không xong'
    $Tom.Add("Chuyển app và AI $([math]::Round($nang / 1MB)) MB sang ổ $o mất $([math]::Round(((Get-Date) - $t).TotalSeconds, 1)) giây")
    $a = Cua_So
    Start-Sleep 6
    Chup 'mo_o_cho_moi'
    Dung ($a.P.Path -eq "$moi\Xuong-video.exe") "app mở ra từ «$($a.P.Path)»"
    Du_Hinh $a
    Dong_App $a
    Dung_Cho $moi
    $con = @(Get-ChildItem $MacDinh -Force -ErrorAction Ignore | Where-Object { $_.FullName -ne $CanhApp })
    Dung (-not $con) "chỗ cũ còn $($con.FullName -join ', ')"
    Dung (Test-Path "$CanhApp\*.mp4") 'chuyển chỗ làm mất video nằm cạnh app'
    if ($o -ne $env:SystemDrive) { $ai = "$moi\ai\gemma-4-e2b.gguf" }
    Dung ((Get-Item $ai).Length -eq $nang) 'AI trong máy không đi theo'
    if ($o -ne $env:SystemDrive) { Dung (-not (Test-Path "$DuLieu\ai")) 'AI trong máy còn ở chỗ cũ' }
    $script:App = $moi
    $script:Exe = "$moi\Xuong-video.exe"
}
Buoc 'Tự cập nhật ở chỗ mới' { Tu_Cap_Nhat }
Buoc 'Cửa sổ gỡ app' {
    $null = Mo $Exe '--go'
    $c = Cua_So
    Start-Sleep 3
    Chup 'go_app'
    Dong_App $c
    Dung (Test-Path $Exe) 'chưa bấm gỡ mà app đã mất'
}
function Go_Sach {
    $video = "$([Environment]::GetFolderPath('MyVideos'))\Xưởng video"
    $soVideo = @(Get-ChildItem $video -File -ErrorAction Ignore).Count
    $soPhim = @(Get-ChildItem $Phim -File -ErrorAction Ignore).Count
    # như lần trước máy bị tắt ngang lúc đang lưu video
    if ($soVideo) { Set-Content "$video\.dang_xuat_1.mp4" 'do dang' }
    $lenh = (Get-ItemProperty $So).QuietUninstallString
    Write-Host $lenh
    Dung ($lenh -match '^"(.+)" (.+)$') 'câu lệnh gỡ sai dạng'
    $m = Cho_Xong (Mo $Matches[1] $Matches[2].Split(' ') 'go') 60
    Dung ($m -eq 0) "mã thoát $m. $(Get-Content "$Ra\go.loi.txt" -Raw -Encoding utf8 -ErrorAction Ignore)"
    Start-Sleep 8
    # người dùng có thư mục video trong chỗ cài app thì ở đó chỉ còn đúng thư mục ấy, không thì chỗ đó phải mất hẳn
    $sot = if ($CanhApp -like "$App\*") { Get-ChildItem $App -Force | Where-Object { $_.FullName -ne $CanhApp } }
    else { Get-Item $App -ErrorAction Ignore }
    $con = @($sot | ForEach-Object FullName) + $DuLieu + $LoiTat | Where-Object { $_ -and (Test-Path $_) }
    Dung (-not $con) "còn sót: $($con -join ', ')"
    Dung (Test-Path "$CanhApp\*.mp4") 'gỡ app làm mất video nằm cạnh app'
    Dung (-not (Test-Path $So)) 'còn mục trong danh sách ứng dụng của Windows'
    $tam = Get-ChildItem $env:TEMP, (Split-Path $App) -Filter 'xuong-video-go-*' -ErrorAction Ignore
    Dung (-not $tam) "còn tệp tạm $($tam.Name)"
    Dung (@(Get-ChildItem $video -File -ErrorAction Ignore).Count -eq $soVideo) 'video đã xuất bị mất'
    Dung (@(Get-ChildItem $Phim -File -ErrorAction Ignore).Count -eq $soPhim) "thư mục tự chọn mất tệp, còn: $((Get-ChildItem $Phim).Name -join ', ')"
    # tìm khắp thư mục của người dùng xem còn gì mang tên app
    $sot = Get-ChildItem $env:LOCALAPPDATA, $env:APPDATA -Recurse -Force -ErrorAction Ignore |
        Where-Object { $_.Name -match 'xuong.?video|Xưởng' -and $_.FullName -notlike "$Ra*" -and $CanhApp -notlike "$($_.FullName)*" }
    $Tom.Add("Gỡ ở $App, còn lại: $(if ($sot) { ($sot.FullName | Select-Object -First 8) -join ', ' } else { 'không còn gì' })")
}
Buoc 'Gỡ sạch' { Go_Sach }
Buoc 'Cài lại chỗ mặc định rồi gỡ' {
    $script:App = $MacDinh
    $script:Exe = "$App\Xuong-video.exe"
    $m = Cho_Xong (Mo "$Ban\Cai-Xuong-video.exe" '--im', '--khong-mo', '--khong-bieu-tuong' 'cai_lai') 300
    Dung ($m -eq 0) "mã thoát $m. $(Get-Content "$Ra\cai_lai.loi.txt" -Raw -Encoding utf8 -ErrorAction Ignore)"
    Dung ((Test-Path $Exe) -and (Test-Path $LoiTat[0]) -and -not (Test-Path $LoiTat[1])) 'cài lại chưa đúng'
    Go_Sach
}

$t = $Tom -join "`n"
if ($Hong.Count) { $t += "`n`n**Chỗ hỏng:**`n" + (($Hong | ForEach-Object { "- $_" }) -join "`n") }
$t | Set-Content "$Ra\tom_tat.md" -Encoding utf8
Write-Host $t
if ($env:GITHUB_STEP_SUMMARY) { $t | Add-Content $env:GITHUB_STEP_SUMMARY -Encoding utf8 }
if ($Hong.Count) { exit 1 }
exit 0
