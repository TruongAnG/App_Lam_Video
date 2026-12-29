# Xưởng video

App làm video từ một câu đề tài hoặc từ lời bạn viết sẵn. Phần mềm Windows có cửa sổ riêng, viết trọn bằng Rust,
không chạy qua trình duyệt.

Bạn gõ đề tài (hoặc dán bài, đưa link, ảnh, tệp chữ), app chia cảnh, chọn hình, đọc giọng, thêm nhạc và tiếng động,
rồi xuất ra tệp MP4. Video dọc, vuông hay ngang đều được.

![App đang mở trên Windows](app/man_hinh.jpg)

Vài video mẫu làm bằng app:

![Tám ảnh bìa video mẫu, mỗi cái một kiểu hình](app/anh_dai_dien.jpg)

## Tải về dùng ngay (Windows 10 và 11, bản 64 bit)

1. Mở [trang tải về](../../releases/latest), bấm vào tệp `Cai-Xuong-video.exe` (chừng 290 MB).
2. Bấm đúp tệp vừa tải, bấm **Cài đặt**. Muốn để app ở ổ hay thư mục khác thì bấm **Chọn chỗ khác** trước. Cài xong app tự mở, ngoài màn hình chính có biểu tượng. Không cần quyền quản trị, không cần cài thêm gì.
   Nếu Windows hiện khung xanh "Windows protected your PC", bấm **More info** rồi **Run anyway**. Khung này hiện vì app chưa mua chữ ký số.
3. Đợi vài giây cho app tự tìm AI miễn phí, tên con AI đang dùng hiện ở góc trên. Gõ đề tài rồi bấm **Làm video**.

**Cập nhật.** App tự xem trang tải về lúc mở lên và vài tiếng một lần. Có bản mới thì app chỉ tải những phần đã đổi, thường chừng 17 MB, rồi dùng ở
lần mở sau. Bấm **Dùng bản mới** thì đổi ngay. Không thích thì tắt trong **Cài đặt**.

**Chuyển sang ổ khác.** Mở lại bộ cài, bấm **Chọn chỗ khác** rồi **Cài đặt**. App dời hẳn sang chỗ mới và chỗ cũ được dọn. Sang ổ khác thì AI trong
máy (2,6 GB) cũng đi theo, nên ổ C không bị đầy. Video đang làm, khoá AI và cài đặt rất nhẹ, vẫn nằm ở `%LOCALAPPDATA%\XuongVideo` và không mất gì.

**Chọn thư mục lưu video.** Lúc đầu video nằm ở `Xưởng video` trong thư mục Video của Windows. Muốn để ở thư mục hay ổ khác thì bấm
**Lưu video** rồi bấm **Chọn thư mục**, trong **Cài đặt** cũng có nút này. App nhớ luôn cho những lần sau. Video đã lưu trước đó vẫn nằm ở chỗ cũ.
Tạo một thư mục ngay trong chỗ cài app để chứa video cũng được, cập nhật hay gỡ app đều không đụng tới nó.

**Gỡ sạch.** Trong app mở **Cài đặt**, bấm **Gỡ app**, hoặc gỡ ở mục Ứng dụng của Windows như mọi phần mềm khác. App, khoá AI, AI trong máy, video
đang làm dở và mọi cài đặt đều bị xoá. Video đã xuất thì được giữ lại, trừ khi bạn chọn xoá luôn. Muốn giữ app mà chỉ xoá dữ liệu thì bấm
**Xoá sạch dữ liệu**.

## Máy cỡ nào thì chạy được

Máy văn phòng bình thường là đủ, không cần card rời.

| Cần gì | Mức |
|---|---|
| Windows | 10 hoặc 11, bản 64 bit |
| RAM | 8 GB thì thoải mái. Máy 4 GB thì app tự đọc giọng từng câu một và trả bộ nhớ sớm hơn |
| Bộ xử lý | 2 nhân là chạy, kể cả đời cũ không có AVX. Càng nhiều nhân thì đọc giọng và lưu video càng nhanh |
| Card đồ hoạ | Card liền trong máy là đủ. Không có card nào thì app tự vẽ bằng bộ xử lý |
| Ổ đĩa | Chừng 300 MB cho app, thêm chỗ cho video |

Đo hai lần trên máy thử của GitHub, thuộc loại yếu: 2 luồng xử lý, RAM 8 GB, không có card đồ hoạ.

| Việc | Đo được |
|---|---|
| Bấm mở tới lúc dùng được | 0,4 giây |
| Bộ nhớ lúc mới mở | 100 MB |
| Bộ nhớ lúc nặng nhất, khi đọc giọng | chừng 670 MB, đọc cả ba thứ tiếng liền nhau thì 930 MB. Nghỉ vài phút là app trả lại, còn dưới 100 MB |
| Bộ xử lý khi để yên | 0,2 % |
| Bộ xử lý khi đang xem video | 20 đến 29 %, cửa sổ chạy 59 khung hình mỗi giây |
| Đọc giọng cho 19 giây lời | 5 đến 8 giây |
| Lưu video 18 giây ở 1080p | 20 đến 31 giây |
| Từ một câu đề tài tới video gần một phút có giọng, AI miễn phí làm hết | 3 đến 4 phút |

Máy có card đồ hoạ thì lưu nhanh hơn, vì app dùng luôn bộ nén phim của card.

## Có gì trong app

- **52 kiểu hình** chia theo 8 repo skill mà app học theo: người que, cắt giấy, phẳng rực màu, khối 3D, bản đồ, biểu đồ,
  sách hoạ, pixel, ra mắt sản phẩm… Mỗi kiểu có video mẫu để xem ngay.
- **7 định dạng kể chuyện** để một chuyên mục không bị lặp: giải thích, kể chuyện, giả định, so sánh, danh sách, mô phỏng,
  phân tích chuyên sâu. Tự chọn, hoặc để AI chọn.
- **Giọng đọc** tiếng Việt, tiếng Anh, tiếng Trung, thêm tiếng Tây Ban Nha, Pháp, Đức, Bồ Đào Nha, Ý, Indonesia. Giọng chạy ngay trên
  máy bạn. Đưa tệp giọng làm ở nơi khác vào hoặc tự thu cũng được, app tự chia cho từng cảnh.
- **Tổ AI** tìm tư liệu, lên ý tưởng, viết kịch bản, soát số liệu, chọn hình, vẽ hình riêng, xem lại lần cuối.
- **Trợ lý** hỏi đáp, sửa cảnh, vẽ hình, làm ảnh bìa, tạo nhân vật mới hoặc vẽ lại nhân vật từ ảnh bạn đưa.
- 1.842 hình, 69 tiếng động, 12 bài nhạc nền, phụ đề chạy theo lời, xuất thêm tệp `.srt`.

## Phần AI dùng gì

- **Viết, soát, vẽ, trả lời**: các AI miễn phí trên mạng do app tự tìm, cộng với khoá của bạn nếu có. Hết lượt thì app tự đổi con khác, cuối cùng là
  AI chạy ngay trong máy.
- **Tìm tư liệu**: Google nếu khoá cho phép, không thì Wikipedia. Khi bạn chọn chỉ lấy chuyện trong 30 ngày qua, app hỏi kho tin GDELT và trang ghi chuyện từng ngày của Wikipedia; hai nơi đều không có thì app nói rõ là đang dùng bài bách khoa. App đọc được link bạn dán.
- **Video đang làm** nằm trên máy bạn.

### AI miễn phí app tự tìm

Lúc mở lên (mỗi ngày một lần, hoặc khi bạn bấm tìm lại), app hỏi thử các AI mạnh đang được chính hãng cho dùng miễn phí mà không cần khoá: ở
OVHcloud AI Endpoints và Kilo Gateway. Mỗi con viết thử một kịch bản tiếng Việt năm câu, rồi ba con nhanh nhất chấm chéo mà không biết bài nào của ai.
Con điểm cao và trả lời nhanh được dùng trước, hết lượt thì app tự đổi sang con kế.

App chỉ dùng cửa miễn phí mà hãng công bố, không lách giới hạn, và bỏ qua các con mà hãng ghi là chỉ để dùng thử. Hãng có thể đổi luật bất cứ lúc nào,
nên danh sách mỗi ngày mỗi khác. Có nơi lưu lại nội dung bạn gửi để cải thiện sản phẩm của họ, nên đừng đưa chuyện riêng tư vào.

### Thêm AI mạnh bằng khoá của bạn

Bấm nút AI ở góc trên, mở **Dùng khoá của riêng bạn**, dán khoá của nơi nào bạn có. Có khoá rồi thì chọn được con nào làm trước ở ô **Ưu tiên dùng**.

| Nơi | Có gì | Lưu ý |
|---|---|---|
| [FPT AI Factory](https://neo.fpt.ai) | GLM-5.4 và Qwen4-35B-A3B | FPT cho miễn phí theo đợt. App chỉ gọi đúng hai con này. Hết đợt thì bấm bỏ nối, vì lúc đó FPT trừ vào số dư của bạn. Mỗi khoá có thể chỉ gọi được một con, nên dán được nhiều khoá |
| [Gemini](https://aistudio.google.com/apikey) | Gemini 4 và các đời trước | Gói miễn phí ít lượt mỗi ngày, nên app để dành nó cho việc viết kịch bản và xem lại bản cuối, việc khác giao cho AI khác |
| [OpenRouter](https://openrouter.ai/settings/keys) | Các con có đuôi `:free` | 50 lượt mỗi ngày nếu không nạp tiền |
| [Z.ai](https://z.ai/manage-apikey/apikey-list) | GLM-4.7-Flash, GLM-4.6V-Flash | Hai con hãng ghi là miễn phí |
| [Groq](https://console.groq.com/keys) | GPT-OSS và vài con khác | Rất nhanh, ít lượt mỗi ngày |

Khoá nằm trong tệp `%LOCALAPPDATA%\XuongVideo\ai_config.json` trên máy bạn và chỉ gửi tới đúng hãng cấp khoá.

### AI chạy trong máy

Không cần khoá, không cần mạng, hỏi bao nhiêu cũng được, và không gửi gì ra ngoài. Bấm nút AI ở góc trên rồi bấm **Tải về máy** (2,6 GB, một lần).
Đây là Gemma 4 E2B của Google, chạy bằng bộ tính riêng viết bằng Rust trong thư mục `nao/`.

| Cần gì | Mức |
|---|---|
| RAM | Máy 8 GB là đủ. AI lấy khoảng 1,4 GB lúc đang viết, rảnh 3 phút thì tự trả lại |
| Bộ xử lý | Đời có AVX2: Intel Core từ khoảng 2013, AMD từ khoảng 2015, trừ vài dòng Pentium và Celeron. Càng nhiều nhân càng nhanh |
| Card đồ hoạ | Không cần |
| Ổ đĩa | Khoảng 3 GB |

Đo trên máy 4 nhân 2,1 GHz: kịch bản một phút viết xong trong khoảng 20 giây, cả video một phút kể cả đọc giọng mất hơn 2 phút. Lúc AI viết, bộ xử lý chạy hết sức.
Nó viết đơn giản hơn AI trên mạng, không tự vẽ được hình mới và không soát lại được số liệu, nên bạn đọc lại kịch bản trước khi đăng.
Cần kín thì bật **Chỉ dùng AI trong máy**.

Không có AI nào thì vẫn xem và sửa 59 mẫu, dựng video từ lời bạn gõ, đọc giọng, thêm nhạc và xuất MP4 được. Các phần này chạy ngay trên máy, không cần mạng.

## Tự dựng từ mã nguồn

Cần [Rust](https://rustup.rs). Trên Windows, khi cài Rust nếu nó hỏi cài thêm "Visual Studio C++ Build Tools" thì đồng ý.
Mở cửa sổ lệnh ở thư mục này rồi chạy lần lượt:

```
cargo giong
cargo build --release -p ung_dung
cargo dong_goi target/release/xuong-video.exe target/ban
```

1. `cargo giong` tải hai bộ giọng đọc miễn phí, khoảng 276 MB, chỉ một lần. Mã SHA-256 được soát trước khi mở.
2. Lệnh thứ hai dựng tệp chạy của app. Lần đầu mất vài phút.
3. `cargo dong_goi` làm bộ cài và các gói cập nhật, để trong thư mục `target/ban`.

Đang sửa mã và muốn mở app ngay thì chạy `cargo run -p ung_dung`, app lấy hình và giọng thẳng trong thư mục `app/`.

Mỗi lần nhánh `main` đổi, GitHub tự dựng, rồi cài, chạy, cập nhật và gỡ thử trên một máy Windows thật (`.github/thu.ps1`). Số bản trong
`ung_dung/Cargo.toml` tăng thì bản mới được đưa lên trang tải về, và app đã cài ở các máy sẽ tự cập nhật theo. App chỉ tải được khi trang tải về mở cho
mọi người xem. Muốn để trang đó ở repo khác thì đổi biến `XUONG_VIDEO_TRANG_TAI` trong `.github/workflows/windows.yml`.

### Nhờ máy Windows của GitHub thử app

Mở tab **Actions** của repo, chọn **Bản Windows**, bấm **Run workflow** rồi chọn nhánh muốn thử. GitHub mượn cho một máy Windows mới, dựng app, cài, bấm
thử từng việc rồi xoá máy đó, mất chừng nửa tiếng. Xong thì kéo xuống cuối trang của lượt chạy: `Cai-Xuong-video` là bộ cài, `ket-qua-thu` là ảnh chụp
màn hình và số đo. Máy này chỉ chạy theo lệnh đã viết sẵn. GitHub không cho dùng nó làm máy điều khiển từ xa.

### Bản xem thử trong claude.ai

Thư mục `web/` là bản cũ hơn của giao diện, để đặt thành một trang riêng (artifact) trong claude.ai. App Windows không dùng tới nó.
Dựng bằng `cargo xay` (cần thêm `rustup target add wasm32-unknown-unknown`), rồi đưa cả thư mục `trang/` lên và khai các quyền: `sample` (kèm tìm web và
ảnh), `db`, `user`, `downloads`, `microphone`, `ui`.

## Trong repo có gì

| Thư mục | Để làm gì |
|---|---|
| `ung_dung/` | App Windows: cửa sổ (egui, vẽ bằng DirectX 12), nghe thử, lưu MP4, tự tìm AI miễn phí, AI trong máy, tìm tư liệu, cài, cập nhật, gỡ |
| `chung/` | Phần dùng chung của app Windows và bản trong claude.ai: tổ AI, trợ lý, lời dặn cho AI, danh sách kiểu và giọng |
| `loi/` | Lõi: kế hoạch cảnh, chia lời, tự khớp hình, máy vẽ 2D và 3D, 52 kiểu hình |
| `giong/` | Giọng đọc: chạy hai mô hình Supertonic 3 và Kokoro bằng Rust |
| `tieng/` | Âm thanh: giải mã, trộn giọng với nhạc, chỉnh độ to, nén AAC, đóng gói MP4 |
| `nao/` | Bộ tính cho AI chạy trong máy: đọc tệp mô hình GGUF, nhân ma trận bằng AVX2, viết từng mẩu chữ |
| `ve_mem/` | Vẽ cửa sổ bằng bộ xử lý, cho máy không có card đồ hoạ: chỉ vẽ lại những chỗ vừa đổi |
| `cong_cu/` | Các lệnh `cargo giong`, `cargo dong_goi`, `cargo xay` và phần làm lại video mẫu |
| `app/` | Hình, phông chữ, tiếng động, nhạc, video mẫu |
| `kich_ban_mau/` | Kịch bản chữ của 59 video mẫu, mỗi mẫu ba thứ tiếng |
| `phong/` | Phông chữ gắn sẵn trong lõi |
| `va/` | Hai thư viện của người khác mà app phải sửa: chỗ vẽ cửa sổ (`egui-wgpu`, cho máy không có card đồ hoạ) và chỗ nhân ma trận (`rten-gemm`, cho bản trên trang) |
| `web/` | Bản xem thử trong claude.ai |

Hình H.264 được nén bằng bộ nén có sẵn của Windows, có card đồ hoạ hỗ trợ thì dùng card cho nhanh.

### Muốn thêm

- **Thêm video mẫu**: viết vào một tệp trong `kich_ban_mau/`, cách viết nằm ở đầu tệp `cong_cu/src/mau.rs`. Rồi chạy
  `cargo run --release -p cong_cu -- mau doc <mã mẫu>` và `… mau bia <mã mẫu>` (cần có ffmpeg).
- **Thêm kiểu hình**: thêm một dòng vào bảng `KIEU` trong `loi/src/kieu.rs`.
- **Thêm định dạng kể chuyện hoặc đổi tên giọng**: `chung/du_lieu.rs`.
- **Dạy app khớp từ với hình**: `loi/src/tu_dien.rs`.

Chạy các bài kiểm: `cargo test --release -p loi -p tieng -p giong -p nao -p ve_mem -p ung_dung -p cong_cu`. Vẽ thử cả 52 kiểu hình với dữ liệu thiếu, thừa, sai đủ
kiểu (chừng một phút): `cargo test --release -p cong_cu -- --ignored`. Để app tự chạy qua các việc chính rồi ghi lại số đo:
`Xuong-video.exe --thu=<thư mục>`.

## Giọng đọc và quyền dùng

Các giọng có sẵn đều miễn phí. App không nhái giọng người thật. Muốn dùng giọng đang được ưa chuộng ở dịch vụ khác thì tạo tệp giọng bên đó,
theo điều khoản của họ, rồi đưa tệp vào app.

Bộ giọng Supertonic 3 theo giấy phép OpenRAIL-M, có kèm danh sách những việc không được dùng giọng để làm. Nên đọc trước khi đăng video để kiếm tiền.

## Nguồn và giấy phép

App học cách vẽ và cách kể từ 8 repo: claude-animation-skills, faceless-video-skills, stickman-video-director, animate,
last30days-skill, opus-video-skills, video-shotcraft, awesome-claude-video-skills. Hình, phông chữ, tiếng động và các thư viện Rust cũng là của
nhiều tác giả khác. Tên, link và toàn văn giấy phép nằm trong [NGUON_VA_GIAY_PHEP.txt](NGUON_VA_GIAY_PHEP.txt).

Phần mã riêng của app chưa chọn giấy phép, nghĩa là chủ repo giữ mọi quyền. Muốn cho người khác dùng lại thì thêm một tệp `LICENSE`.
