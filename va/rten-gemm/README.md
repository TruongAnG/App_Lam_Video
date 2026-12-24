# rten-gemm 0.28.0 (bản sửa)

Thư viện nhân ma trận của dự án [rten](https://github.com/robertknight/rten), tác giả Robert Knight, giấy phép
MIT hoặc Apache-2.0 (ghi trong `Cargo.toml` gốc). Ở đây dùng theo Apache-2.0, bản đầy đủ nằm trong `LICENSE`.

Chỉ một chỗ khác bản gốc, trong `src/kernels/wasm.rs`: số hàng của khối nhân giảm từ 8 xuống 4 (hoặc 6 khi có lệnh nhân
cộng gộp). Máy tính thường có 16 thanh ghi véc-tơ, khối 8 hàng không vừa nên trình duyệt phải chép qua chép lại liên tục.
Sửa xong, đọc giọng trong trình duyệt nhanh hơn rõ.

Bản gốc tự mô tả: "This crate contains optimized matrix-multiplication implementations, for both floating point and int8 inputs."
