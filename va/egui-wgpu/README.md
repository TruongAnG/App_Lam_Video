# egui-wgpu 0.38.1 (bản sửa)

Phần vẽ cửa sổ của dự án [egui](https://github.com/emilk/egui), tác giả Emil Ernerfeldt và cộng sự, giấy phép
MIT hoặc Apache-2.0. Bản đầy đủ nằm trong `LICENSE-MIT` và `LICENSE-APACHE`.

Khác bản gốc hai chỗ, trong `src/egui.wgsl` và `src/renderer.rs`: hai công tắc «rắc hạt» và «lọc ảnh bằng tay» được
chốt ngay lúc dựng bộ vẽ, thay vì hỏi lại ở từng điểm ảnh. Bản gốc dịch sang DirectX 12 ra chừng 350 lệnh cho mỗi điểm
ảnh, trong đó có 20 phép chia số nguyên. Card đồ hoạ thật bỏ qua được phần thừa, còn máy không có card phải tính bằng bộ
xử lý nên mỗi lần vẽ cửa sổ mất nửa giây. Bản sửa còn 11 lệnh.

Khi egui có bản mới, xem lại chỗ này: nếu bản gốc đã tự chốt công tắc thì bỏ thư mục này đi.
