# egui-wgpu 0.38.1 (bản sửa)

Phần vẽ cửa sổ của dự án [egui](https://github.com/emilk/egui), tác giả Emil Ernerfeldt và cộng sự, giấy phép
MIT hoặc Apache-2.0. Bản đầy đủ nằm trong `LICENSE-MIT` và `LICENSE-APACHE`.

Khác bản gốc hai chỗ:

1. **Máy không có card đồ hoạ thì vẽ thẳng trên bộ xử lý** (`src/winit.rs`, bộ vẽ nằm ở `ve_mem/`). Ở máy như vậy
   (máy ảo, máy chủ), Windows đưa ra một card giả tên «Microsoft Basic Render Driver»; vẽ qua nó mất chừng nửa giây
   một khung hình. Máy có card thì mọi thứ vẫn đi đường cũ. Muốn ép một cách để so sánh thì đặt biến
   `XUONG_VIDEO_VE=mem` (luôn vẽ bằng bộ xử lý) hoặc `XUONG_VIDEO_VE=card` (luôn vẽ bằng card, kể cả card giả).
2. **Bớt việc cho mỗi điểm ảnh** (`src/egui.wgsl`, `src/renderer.rs`): hai công tắc «rắc hạt» và «lọc ảnh bằng tay»
   được chốt ngay lúc dựng bộ vẽ, thay vì hỏi lại ở từng điểm. Bản gốc dịch sang DirectX 12 ra chừng 350 lệnh cho mỗi
   điểm ảnh, bản sửa còn 11.

Khi egui có bản mới, xem lại hai chỗ này: bản gốc đã tự làm rồi thì bỏ thư mục này đi.
