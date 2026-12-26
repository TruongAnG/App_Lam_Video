//! Các bảng cố định của app: định dạng nội dung, giọng đọc, thứ tiếng, nhạc.

/// Một định dạng nội dung: cách kể, mục tiêu và khung để tổ AI bám theo
pub struct DinhDang {
    pub ma: &'static str,
    pub ten: &'static str,
    pub anh: &'static str,
    pub muc_tieu: &'static str,
    pub vi_du: &'static str,
    /// Khung kể, đưa cho người viết
    pub khung: &'static str,
    /// Cách bày hình hợp với định dạng
    pub hinh: &'static str,
}

/// Bảy định dạng dùng chung cho mọi chuyên mục
pub const DINH_DANG: &[DinhDang] = &[
    DinhDang { ma: "giai_thich", ten: "Giải thích", anh: "Explainer", muc_tieu: "Người xem hiểu ra một điều", vi_du: "Tại sao tiền mất giá?",
        khung: "Mở bằng câu hỏi về một chuyện ai cũng thấy hằng ngày. Trả lời ngắn một câu gây bất ngờ. Rồi đi từng bước của cơ chế, mỗi bước gắn với một ví dụ đời thường. Gỡ một hiểu lầm hay gặp. Kết bằng một câu người xem nhớ được và kể lại được.",
        hinh: "chuoi, phong_to, so_sanh, nhieu_hinh" },
    DinhDang { ma: "ke_chuyen", ten: "Kể chuyện", anh: "Storytelling", muc_tieu: "Giữ người xem tới câu cuối", vi_du: "Một đế chế từng thống trị thế giới",
        khung: "Mở giữa lúc gay cấn nhất. Quay lại đầu: ai, ở đâu, muốn điều gì. Trở ngại lớn dần, các cảnh nối nhau bằng 'nhưng' hoặc 'vì thế', không nối bằng 'và rồi'. Có một bước ngoặt. Kết ngắn, để lại dư âm. Chỉ dùng nhân vật và biến cố có thật khi kể chuyện thật.",
        hinh: "nhan_vat, doi_thoai, hanh_trinh, moc_thoi_gian" },
    DinhDang { ma: "gia_dinh", ten: "Giả định", anh: "What If", muc_tieu: "Khơi tò mò", vi_du: "Nếu Internet biến mất trong 30 ngày?",
        khung: "Mở bằng 'Nếu…'. Rồi đi theo mốc thời gian: phút đầu, ngày đầu, tuần đầu, tháng đầu. Mỗi mốc một hệ quả cụ thể, nặng hơn mốc trước, có lý do vì sao. Nói rõ chỗ nào là suy đoán. Kết bằng điều khiến người xem nhìn lại chuyện hôm nay.",
        hinh: "nhan_vat, chuoi, so_lon, moc_thoi_gian" },
    DinhDang { ma: "so_sanh", ten: "So sánh", anh: "Comparison", muc_tieu: "Tạo tranh luận", vi_du: "Minecraft hay Roblox?",
        khung: "Giới thiệu hai bên trong một câu và hỏi bên nào hơn. Ba tới năm vòng, mỗi vòng một tiêu chí, nói số liệu hoặc điểm mạnh của cả hai, rồi chốt ai thắng vòng đó. Có một vòng cho kết quả bất ngờ. Kết: mỗi bên hợp với ai, mời người xem chọn phe. Công bằng, không chê bai nhóm người nào.",
        hinh: "so_sanh, bieu_do, doi_thoai, so_lon" },
    DinhDang { ma: "danh_sach", ten: "Danh sách", anh: "Top/List", muc_tieu: "Dễ xem, dễ chia sẻ", vi_du: "10 sự thật kỳ lạ về đại dương",
        khung: "Nói ngay có bao nhiêu điều và hé lộ điều cuối. Đi từ khá lạ tới lạ nhất, mỗi điều một hoặc hai cảnh, có số thứ tự. Điều số 1 mạnh nhất. Kết bằng câu hỏi người xem thích điều nào.",
        hinh: "vat_the, phong_to, so_lon, danh_sach" },
    DinhDang { ma: "mo_phong", ten: "Mô phỏng", anh: "Simulation", muc_tieu: "Thấy tận mắt hệ thống chạy", vi_du: "Một xã hội không có tiền sẽ vận hành ra sao?",
        khung: "Đặt luật chơi thật rõ: một thế giới nhỏ có bao nhiêu người, đổi đúng một luật. Cho chạy từng vòng: ngày 1, ngày 10, năm 1. Mỗi vòng cho thấy trạng thái bằng số hoặc mức tăng giảm. Có một hiện tượng bất ngờ tự nảy sinh. Kết: hệ thống ổn định hay sụp đổ, và ngoài đời đã có chỗ nào giống vậy. Nói rõ số trong mô phỏng là giả định.",
        hinh: "dam_dong, duong_di, bieu_do, so_lon" },
    DinhDang { ma: "phan_tich", ten: "Phân tích sâu", anh: "Deep Dive", muc_tieu: "Tạo chiều sâu và uy tín", vi_du: "Vì sao một trò chơi thành hiện tượng toàn cầu?",
        khung: "Mở bằng một nhận định rõ ràng. Cho bối cảnh ngắn. Ba lớp nguyên nhân, mỗi lớp có bằng chứng hoặc số liệu, có nói cả ý kiến ngược lại. Nối các lớp lại thành một bức tranh. Kết luận, và nói thật chỗ nào chưa chắc.",
        hinh: "bieu_do, duong_di, chuoi, phong_to" },
];

/// Công thức riêng lấy từ các repo, thêm vào sau bảy định dạng chung
pub const DINH_DANG_THEM: &[DinhDang] = &[
    DinhDang { ma: "sinh_ton", ten: "Sinh tồn từng ngày", anh: "Survival", muc_tieu: "Nghẹt thở, muốn biết đoạn sau", vi_du: "Bạn lạc giữa sa mạc, ngày đầu tiên…",
        khung: "Gọi người xem là 'bạn'. Đặt bạn vào chỗ nguy hiểm ngay câu đầu. Đi theo từng ngày hoặc từng giờ, mỗi mốc cơ thể và hoàn cảnh đổi thế nào, lựa chọn đúng và sai. Kết: bạn sống được bao lâu và điều quan trọng nhất cần nhớ.",
        hinh: "nhan_vat, so_lon, moc_thoi_gian, phong_to" },
    DinhDang { ma: "san_pham", ten: "Giới thiệu sản phẩm", anh: "Product", muc_tieu: "Người xem muốn thử", vi_du: "Giới thiệu quán cà phê mới của bạn",
        khung: "Một câu nói đúng nỗi bực của khách. Cho thấy sản phẩm. Ba lợi ích, mỗi lợi ích một cảnh, nói bằng việc khách làm được chứ không khoe tính năng. Một bằng chứng có thật nếu người dùng có đưa. Kết bằng lời mời rõ ràng. Không bịa số, không bịa lời khen.",
        hinh: "vat_the, man_hinh, nhieu_hinh, chu_lon" },
    DinhDang { ma: "meo", ten: "Mẹo từng bước", anh: "How-to", muc_tieu: "Xem xong làm được ngay", vi_du: "Cách giữ rau tươi cả tuần",
        khung: "Nói kết quả trước. Rồi tới từng bước, mỗi bước một cảnh, bắt đầu bằng động từ. Nhắc một lỗi hay mắc. Kết: tóm lại bằng một dòng.",
        hinh: "danh_sach, vat_the, nhieu_hinh, chu_lon" },
    DinhDang { ma: "loi_tho", ten: "Lời thơ, lời hát", anh: "Lyric", muc_tieu: "Có cảm xúc, hợp nhạc", vi_du: "Bài thơ về mẹ của bạn",
        khung: "Giữ nguyên lời người dùng đưa, mỗi câu một cảnh. Nếu tự viết thì câu ngắn, có vần, có hình ảnh. Không chép lời bài hát có bản quyền.",
        hinh: "chu_lon, nhan_vat, vat_the" },
];

pub fn dinh_dang(ma: &str) -> Option<&'static DinhDang> {
    DINH_DANG.iter().chain(DINH_DANG_THEM).find(|d| d.ma == ma)
}

/// Một giọng đọc có sẵn: chất giọng gốc, cộng chỉnh cao độ, nhịp hoặc trộn hai giọng
pub struct GiongDoc {
    pub ma: &'static str,
    pub ten: &'static str,
    pub ta: &'static str,
    pub so: usize,
    pub cao: f64,
    pub nhanh: f32,
    pub tron: Option<usize>,
}
const fn g(
    ma: &'static str,
    ten: &'static str,
    ta: &'static str,
    so: usize,
    cao: f64,
    nhanh: f32,
    tron: Option<usize>,
) -> GiongDoc {
    GiongDoc { ma, ten, ta, so, cao, nhanh, tron }
}
/// Giọng cho tiếng Việt, Anh và các thứ tiếng dùng chữ La-tinh. Bộ gốc có 5 giọng nữ (0-4) và 5 giọng nam (5-9).
pub const GIONG: &[GiongDoc] = &[
    g("m5", "Bác Tư", "nam, ấm, kể chuyện", 9, 1.0, 1.18, None),
    g("m2", "Anh Long", "nam, trầm, điềm tĩnh", 6, 1.0, 1.2, None),
    g("m1", "Anh Huy", "nam, sôi nổi", 5, 1.0, 1.22, None),
    g("m3", "Anh Quân", "nam, rõ, dẫn chương trình", 7, 1.0, 1.12, None),
    g("m4", "Nam", "nam trẻ, nhẹ", 8, 1.0, 1.2, None),
    g("f1", "Chị Hà", "nữ, êm, chậm rãi", 0, 1.0, 1.22, None),
    g("f2", "Mai", "nữ trẻ, tươi vui", 1, 1.0, 1.16, None),
    g("f3", "Chị Linh", "nữ, rõ, đọc tin", 2, 1.0, 1.25, None),
    g("f4", "Vy", "nữ, nhanh gọn", 3, 1.0, 1.12, None),
    g("f5", "Cô Lan", "nữ, hiền", 4, 1.0, 1.2, None),
    g("tron_nam", "Anh Phong", "nam, vừa ấm vừa sôi nổi", 5, 1.0, 1.2, Some(9)),
    g("tron_nu", "Chị Thảo", "nữ, dịu và rõ", 0, 1.0, 1.2, Some(2)),
    g("be", "Bé Tí", "giọng trẻ con", 1, 1.26, 1.14, None),
    g("ong", "Ông Bảy", "ông già kể chuyện xưa", 9, 0.9, 1.06, None),
    g("khong_lo", "Khổng lồ", "rất trầm, hợp quái vật, vũ trụ", 6, 0.8, 1.06, None),
    g("tinh_nghich", "Tinh nghịch", "cao và lanh, hợp hoạt hình", 5, 1.32, 1.2, None),
];
/// Giọng tiếng Trung (bộ riêng, tải thêm khi cần). `so` là thứ tự trong bộ đã cắt gọn.
pub const GIONG_TRUNG: &[GiongDoc] = &[
    g("zf1", "Tiểu Mỹ", "nữ, dịu", 0, 1.0, 1.05, None),
    g("zf2", "Tiểu Vân", "nữ, tươi", 1, 1.0, 1.05, None),
    g("zf3", "Tiểu Hà", "nữ, rõ", 2, 1.0, 1.05, None),
    g("zf4", "A Lệ", "nữ, trầm hơn", 3, 1.0, 1.05, None),
    g("zm1", "A Minh", "nam, ấm", 4, 1.0, 1.05, None),
    g("zm2", "A Cường", "nam, trầm", 5, 1.0, 1.05, None),
    g("zm3", "Tiểu Long", "nam trẻ", 6, 1.0, 1.05, None),
    g("zm4", "Lão Vương", "nam, kể chuyện", 7, 1.0, 1.0, None),
];
pub fn ds_giong(ngu: &str) -> &'static [GiongDoc] {
    if ngu == "zh" {
        GIONG_TRUNG
    } else {
        GIONG
    }
}
pub fn giong(ma: &str, ngu: &str) -> &'static GiongDoc {
    let ds = ds_giong(ngu);
    ds.iter().find(|g| g.ma == ma).unwrap_or(&ds[0])
}
/// Giọng hợp với một kiểu hình (bảng kiểu ghi 0-4 là nam, 5-9 là nữ)
pub fn giong_cua_kieu(kieu: &str, ngu: &str) -> &'static str {
    let n = loi::kieu::lay(kieu).giong as usize;
    if ngu == "zh" {
        return ["zm3", "zm2", "zm1", "zm3", "zm4", "zf1", "zf2", "zf3", "zf3", "zf4"][n.min(9)];
    }
    ["m1", "m2", "m3", "m4", "m5", "f1", "f2", "f3", "f4", "f5"][n.min(9)]
}

/// Thứ tiếng của video. Ba thứ tiếng đầu hiện thành nút, còn lại nằm trong danh sách.
pub const NGU: &[(&str, &str, &str)] = &[
    ("vi", "Tiếng Việt", "tiếng Việt"),
    ("en", "Tiếng Anh", "tiếng Anh"),
    ("zh", "Tiếng Trung", "tiếng Trung giản thể"),
    ("es", "Tây Ban Nha", "tiếng Tây Ban Nha"),
    ("fr", "Pháp", "tiếng Pháp"),
    ("de", "Đức", "tiếng Đức"),
    ("pt", "Bồ Đào Nha", "tiếng Bồ Đào Nha"),
    ("it", "Ý", "tiếng Ý"),
    ("id", "Indonesia", "tiếng Indonesia"),
];
pub fn ten_ngu(ma: &str) -> &'static str {
    NGU.iter().find(|n| n.0 == ma).map_or("tiếng Việt", |n| n.2)
}
/// Câu nghe thử của từng thứ tiếng
pub fn cau_thu(ngu: &str) -> &'static str {
    match ngu {
        "en" => "Hi there! This is how I will read your video.",
        "zh" => "你好！我会这样读你的视频。",
        "es" => "¡Hola! Así voy a leer tu video.",
        "fr" => "Bonjour ! Voici comment je lirai votre vidéo.",
        "de" => "Hallo! So werde ich dein Video vorlesen.",
        "pt" => "Olá! É assim que vou ler o seu vídeo.",
        "it" => "Ciao! Leggerò così il tuo video.",
        "id" => "Halo! Begini cara saya membacakan videomu.",
        _ => "Chào bạn! Mình sẽ đọc video của bạn bằng giọng này.",
    }
}

pub const DAI: &[(u32, &str)] =
    &[(20, "20 giây"), (30, "30 giây"), (45, "45 giây"), (60, "1 phút"), (90, "90 giây"), (180, "3 phút")];
pub const KHUNG: &[(&str, &str, &str)] = &[
    ("9:16", "Dọc", "TikTok, Reels, Shorts"),
    ("1:1", "Vuông", "Facebook, Instagram"),
    ("16:9", "Ngang", "YouTube, tivi"),
];
