# Xưởng video

App làm video từ một câu đề tài hoặc từ lời bạn viết sẵn. Tải về là chạy trên Windows, viết bằng Rust.

Bạn gõ đề tài (hoặc dán bài, đưa link, ảnh, tệp chữ), app chia cảnh, chọn hình, đọc giọng, thêm nhạc và tiếng động,
rồi xuất ra tệp MP4. Video dọc, vuông hay ngang đều được.

![Màn hình chính của app](app/man_hinh.jpg)

Vài video mẫu làm bằng app:

![Tám ảnh bìa video mẫu, mỗi cái một kiểu hình](app/anh_dai_dien.jpg)

## Tải về dùng ngay (Windows 10 và 11)

1. Mở [trang tải về](../../releases/latest), bấm vào tệp `Xuong-video-windows.zip`.
2. Bấm chuột phải vào tệp vừa tải, chọn **Giải nén tất cả** (Extract All).
3. Mở thư mục vừa giải nén, bấm đúp `Xuong-video.exe`.
   Nếu Windows hiện khung xanh "Windows protected your PC", bấm **More info** rồi **Run anyway**. Khung này hiện vì app chưa mua chữ ký số.
4. Bấm **Nối AI** ở góc trên, làm theo ba bước để lấy khoá miễn phí của Google. Chỉ làm một lần.

App không cài gì vào Windows, đóng cửa sổ là tắt hẳn. Muốn gỡ thì xoá thư mục đã giải nén và thư mục `%LOCALAPPDATA%\XuongVideo`.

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

| | Bản tải về | Đặt thành trang riêng trong claude.ai |
|---|---|---|
| Viết, soát, vẽ, trả lời | Gemini của Google, thêm Groq nếu muốn, bằng khoá miễn phí của bạn | Claude của tài khoản đang mở trang |
| Tìm tư liệu | Google nếu khoá cho phép, không thì Wikipedia và tin báo của GDELT; đọc được link bạn dán | Tìm trên mạng của Claude |
| Lưu video đang làm | Trên máy | Theo tài khoản, mở máy nào cũng thấy |

Khoá nằm trong tệp `%LOCALAPPDATA%\XuongVideo\ai_config.json` trên máy bạn và chỉ gửi tới đúng hãng cấp khoá. Với gói miễn phí, Google có thể dùng
nội dung bạn gửi để cải thiện sản phẩm của họ, nên đừng đưa chuyện riêng tư vào.

Chưa nối AI thì vẫn xem và sửa 59 mẫu, dựng video từ lời bạn gõ, đọc giọng, thêm nhạc và xuất MP4 được. Các phần này chạy ngay trên máy, không cần mạng.

## Tự dựng từ mã nguồn

Cần: [Rust](https://rustup.rs) và Chrome hoặc Edge. Trên Windows, khi cài Rust nếu nó hỏi cài thêm
"Visual Studio C++ Build Tools" thì đồng ý.

Mở cửa sổ lệnh ở thư mục này rồi chạy lần lượt:

```
cargo giong
cargo xay
cargo mo
```

1. `cargo giong` tải hai bộ giọng đọc miễn phí, khoảng 276 MB, chỉ một lần. Mã SHA-256 được soát trước khi mở.
   Chỉ cần tiếng Việt và tiếng Anh thì chạy `cargo giong viet` (129 MB).
2. `cargo xay` dựng app ra thư mục `trang/`. Lần đầu mất vài phút. Đang sửa mã và muốn thử nhanh thì dùng `cargo xay nhanh`.
3. `cargo mo` mở app ở http://127.0.0.1:8123. Chỉ máy này vào được.

Muốn ra tệp chạy như bản tải về (làm trên Windows, sau khi đã chạy `cargo giong` và `cargo xay`):

```
cargo build --release -p ung_dung
cargo dong_goi target/release/xuong-video.exe
```

Tệp zip nằm ở `target/Xuong-video-windows.zip`. Mỗi lần có thay đổi ở nhánh `main`, GitHub cũng tự dựng, mở thử trên một máy Windows, và đưa lên
trang tải về khi số bản trong `ung_dung/Cargo.toml` tăng.

Muốn đặt thành trang riêng (artifact) trong claude.ai thì đưa cả thư mục `trang/` lên và khai các quyền: `sample` (kèm tìm web và ảnh), `db`, `user`,
`downloads`, `microphone`, `ui`.

## Trong repo có gì

| Thư mục | Để làm gì |
|---|---|
| `loi/` | Lõi: kế hoạch cảnh, chia lời, tự khớp hình, máy vẽ 2D và 3D, 52 kiểu hình |
| `giong/` | Giọng đọc: chạy hai mô hình Supertonic 3 và Kokoro bằng Rust |
| `tieng/` | Âm thanh: giải mã, trộn giọng với nhạc, chỉnh độ to, nén AAC, đóng gói MP4 |
| `web/` | Giao diện (Leptos) và các luồng nền chạy trong trình duyệt |
| `ung_dung/` | Tệp chạy của bản tải về: mở cửa sổ app, giữ khoá, hỏi Gemini và Groq, tìm tư liệu |
| `cong_cu/` | Các lệnh `cargo xay`, `cargo giong`, `cargo mo`, `cargo dong_goi`, bài thử trọn đường và phần làm lại video mẫu |
| `app/` | Hình, phông chữ, tiếng động, nhạc, video mẫu |
| `kich_ban_mau/` | Kịch bản chữ của 59 video mẫu, mỗi mẫu ba thứ tiếng |
| `phong/` | Phông chữ gắn sẵn trong lõi |
| `va/` | Một thư viện nhân ma trận được sửa cho nhanh hơn trong trình duyệt |

Mọi thứ từ vẽ hình, đọc giọng, trộn tiếng tới đóng gói MP4 đều là Rust biên dịch sang WebAssembly. Cửa sổ app dùng Edge hoặc Chrome có sẵn trên
máy, và việc nén hình H.264 dùng bộ nén của trình duyệt đó. Hai tệp `web/index.html` và `web/tho.js` chỉ có vài dòng để bật lõi Rust lên.

### Muốn thêm

- **Thêm video mẫu**: viết vào một tệp trong `kich_ban_mau/`, cách viết nằm ở đầu tệp `cong_cu/src/mau.rs`. Rồi chạy
  `cargo run --release -p cong_cu -- mau doc <mã mẫu>` và `… mau bia <mã mẫu>` (cần có ffmpeg).
- **Thêm kiểu hình**: thêm một dòng vào bảng `KIEU` trong `loi/src/kieu.rs`.
- **Thêm định dạng kể chuyện hoặc đổi tên giọng**: `web/src/du_lieu.rs`.
- **Dạy app khớp từ với hình**: `loi/src/tu_dien.rs`.

Chạy các bài kiểm: `cargo test --release`. Vẽ thử cả 52 kiểu hình với dữ liệu thiếu, thừa, sai đủ kiểu (chừng một phút):
`cargo test --release -p cong_cu -- --ignored`.
Thử trọn đường như người dùng, từ mở app tới lưu MP4: `cargo run --release -p cong_cu -- thu <tệp chạy>`.

## Giọng đọc và quyền dùng

Các giọng có sẵn đều miễn phí. App không nhái giọng người thật. Muốn dùng giọng đang được ưa chuộng ở dịch vụ khác thì tạo tệp giọng bên đó,
theo điều khoản của họ, rồi đưa tệp vào app.

Bộ giọng Supertonic 3 theo giấy phép OpenRAIL-M, có kèm danh sách những việc không được dùng giọng để làm. Nên đọc trước khi đăng video để kiếm tiền.

## Nguồn và giấy phép

App học cách vẽ và cách kể từ 8 repo: claude-animation-skills, faceless-video-skills, stickman-video-director, animate,
last30days-skill, opus-video-skills, video-shotcraft, awesome-claude-video-skills. Hình, phông chữ, tiếng động và các thư viện Rust cũng là của
nhiều tác giả khác. Tên, link và toàn văn giấy phép nằm trong [NGUON_VA_GIAY_PHEP.txt](NGUON_VA_GIAY_PHEP.txt).

Phần mã riêng của app chưa chọn giấy phép, nghĩa là chủ repo giữ mọi quyền. Muốn cho người khác dùng lại thì thêm một tệp `LICENSE`.
