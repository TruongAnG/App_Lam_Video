// Luồng nền: nạp cùng một lõi Rust rồi chuyển lệnh cho nó. Mọi việc nặng nằm trong Rust.
importScripts('xuong.js');
let tho = null;
const cho = [];
const lam = (d) => {
  let r;
  try { r = tho.nhan(d); } catch (e) { r = { loi: String((e && e.message) || e), chet: e instanceof WebAssembly.RuntimeError }; }
  r.so = d.so;
  self.postMessage(r, r.chuyen || []);
};
self.onmessage = async (e) => {
  if (e.data.mo_dun) {
    await wasm_bindgen({ module_or_path: e.data.mo_dun });
    tho = new wasm_bindgen.Tho();
    cho.splice(0).forEach(lam);
  } else if (tho) lam(e.data); else cho.push(e.data);
};
