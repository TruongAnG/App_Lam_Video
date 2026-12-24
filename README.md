# Xưởng video

App làm video từ một câu đề tài hoặc từ lời bạn viết sẵn. Chạy ngay trong trình duyệt, viết bằng Rust.

Bạn gõ đề tài (hoặc dán bài, đưa link, ảnh, tệp chữ), app chia cảnh, chọn hình, đọc giọng, thêm nhạc và tiếng động,
rồi xuất ra tệp MP4. Video dọc, vuông hay ngang đều được.

![Màn hình chính của app](app/man_hinh.jpg)

Vài video mẫu làm bằng app:

![Tám ảnh bìa video mẫu, mỗi cái một kiểu hình](app/anh_dai_dien.jpg)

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

## Chạy trên máy của bạn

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

### Phần nào cần claude.ai

Tổ AI, trợ lý, tạo nhân vật bằng AI, tìm trên mạng, dịch và lưu vào tài khoản dùng Claude của trang claude.ai, nên chỉ chạy khi
thư mục `trang/` được đặt thành một trang riêng (artifact) trong claude.ai. Trang đó cần khai các quyền: `sample` (kèm tìm web và
ảnh), `db`, `user`, `downloads`, `microphone`, `ui`.

Chạy trên máy thì những phần này tắt. Còn lại vẫn đủ: xem và sửa 59 mẫu, dựng video từ lời bạn gõ, đọc giọng, nhạc, xuất MP4.
Video đang làm được lưu trong trình duyệt.

## Trong repo có gì

| Thư mục | Để làm gì |
|---|---|
| `loi/` | Lõi: kế hoạch cảnh, chia lời, tự khớp hình, máy vẽ 2D và 3D, 52 kiểu hình |
| `giong/` | Giọng đọc: chạy hai mô hình Supertonic 3 và Kokoro bằng Rust |
| `tieng/` | Âm thanh: giải mã, trộn giọng với nhạc, chỉnh độ to, nén AAC, đóng gói MP4 |
| `web/` | Giao diện (Leptos) và các luồng nền chạy trong trình duyệt |
| `cong_cu/` | Các lệnh `cargo xay`, `cargo giong`, `cargo mo` và phần làm lại video mẫu |
| `app/` | Hình, phông chữ, tiếng động, nhạc, video mẫu |
| `kich_ban_mau/` | Kịch bản chữ của 59 video mẫu, mỗi mẫu ba thứ tiếng |
| `phong/` | Phông chữ gắn sẵn trong lõi |
| `va/` | Một thư viện nhân ma trận được sửa cho nhanh hơn trong trình duyệt |

Mọi thứ từ vẽ hình, đọc giọng, trộn tiếng tới đóng gói MP4 đều là Rust biên dịch sang WebAssembly. Riêng việc nén hình H.264 dùng bộ
nén có sẵn trong trình duyệt. Hai tệp `web/index.html` và `web/tho.js` chỉ có vài dòng để bật lõi Rust lên.

### Muốn thêm

- **Thêm video mẫu**: viết vào một tệp trong `kich_ban_mau/`, cách viết nằm ở đầu tệp `cong_cu/src/mau.rs`. Rồi chạy
  `cargo run --release -p cong_cu -- mau doc <mã mẫu>` và `… mau bia <mã mẫu>` (cần có ffmpeg).
- **Thêm kiểu hình**: thêm một dòng vào bảng `KIEU` trong `loi/src/kieu.rs`.
- **Thêm định dạng kể chuyện hoặc đổi tên giọng**: `web/src/du_lieu.rs`.
- **Dạy app khớp từ với hình**: `loi/src/tu_dien.rs`.

Chạy các bài kiểm: `cargo test --release`. Vẽ thử cả 52 kiểu hình với dữ liệu thiếu, thừa, sai đủ kiểu (chừng một phút):
`cargo test --release -p cong_cu -- --ignored`.

## Giọng đọc và quyền dùng

Các giọng có sẵn đều miễn phí. App không nhái giọng người thật. Muốn dùng giọng đang được ưa chuộng ở dịch vụ khác thì tạo tệp giọng bên đó,
theo điều khoản của họ, rồi đưa tệp vào app.

Bộ giọng Supertonic 3 theo giấy phép OpenRAIL-M, có kèm danh sách những việc không được dùng giọng để làm. Nên đọc trước khi đăng video để kiếm tiền.

## Nguồn và giấy phép

App học cách vẽ và cách kể từ 8 repo: claude-animation-skills, faceless-video-skills, stickman-video-director, animate,
last30days-skill, opus-video-skills, video-shotcraft, awesome-claude-video-skills. Hình, phông chữ, tiếng động và các thư viện Rust cũng là của
nhiều tác giả khác. Tên, link và toàn văn giấy phép nằm trong [NGUON_VA_GIAY_PHEP.txt](NGUON_VA_GIAY_PHEP.txt).

Phần mã riêng của app chưa chọn giấy phép, nghĩa là chủ repo giữ mọi quyền. Muốn cho người khác dùng lại thì thêm một tệp `LICENSE`.
