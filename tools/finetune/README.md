# Fine-tune mạng AnteZero trên GPU miễn phí (Kaggle / Google Colab)

Thư mục này chứa pipeline chuẩn bị sẵn để fine-tune tiếp từ checkpoint `antezero-v0.2.0.pt` trên đủ **15 bộ bài** và **Stake 1–8 (White → Gold)**, giữ nguyên định dạng trọng số `net.bin` tương thích trực tiếp với app Rust (`crates/net`).

## Lưu ý thực tế trước khi chạy

- Qua kiểm tra metadata bên trong `antezero-v0.2.0.pt`: mô hình đã được train khoảng **8,67 tỷ bước** trên cả 15 bộ bài (tăng trọng số `painted`, `anaglyph`, `plasma`, `erratic`) và cả Stake 1–8 (`allow_skip=False`), kèm sẵn **frozen decoupled critic**.
- Những điểm đã được xử lý sẵn để chạy ổn định trên Kaggle/Colab:
  1. File phát hành `v0.2.0.pt` **không có `opt` state** — `prepare_start.py init` tạo `start.pt` kèm AdamW mới và giữ nguyên cả `model` lẫn `critic`.
  2. `v0.2.0` bật `bf16_encoder=True` (Ampere+) — tự tắt về `float32` cho T4/P100.
  3. **Tự kiểm tra `rustc --edition=2024` + `isolate_lowest_one()`**: nếu Rust cài sẵn trên Kaggle/Colab quá cũ thì tự `rustup update stable` trước khi build.
  4. **Build wheel thay vì `maturin develop`**: chạy `maturin build --release` rồi `pip install --force-reinstall --no-deps` nên không lỗi khi môi trường không phải virtualenv; tự đảm bảo `numpy>=2.0,<3` và `maturin>=1.9,<2`.
  5. **Không cần `pip install -e agent` (`uv_build` / Python 3.12+)**: notebook tự nạp `agent/src` qua `PYTHONPATH`, tương thích cả Python 3.10+.
  6. **Resume đa nền tảng & eval nhẹ**: Cell 5 luôn ép `--set run_dir=<PERSIST_DIR>/runs` (đổi giữa Colab/Kaggle không lỗi đường dẫn cũ); Cell 6 dùng `--batch 128` để tránh OOM/đơ trên 2–4 vCPU và in bảng chênh lệch A/B theo từng stake/deck.

## Các file trong thư mục

- `prepare_start.py` — tạo `start.pt` để bắt đầu/resume (mặc định `--total-steps 200000000`), và `average` để lấy trung bình nhiều checkpoint `u*.pt`.
- `kaggle_finetune.ipynb` — notebook độc lập chạy trọn gói trên cả **Kaggle** và **Google Colab**.

## Cách chạy trên Kaggle (khuyên dùng)

1. Tạo Notebook mới trên Kaggle → **File → Import Notebook** → tải lên `tools/finetune/kaggle_finetune.ipynb`.
2. Ở cột Settings bên phải:
   - **Accelerator:** `GPU T4 x2` (hoặc `T4` / `P100` — pipeline chỉ dùng 1 GPU nhưng máy `T4 x2` thường có CPU/RAM ổn hơn).
   - **Internet:** `On` (để tải mã nguồn AnteZero đúng commit `c6f68bf` và file `antezero-v0.2.0.pt`).
3. Chạy lần lượt từ Cell 1 đến Cell 6:
   - **Phiên 1:** tự tải `antezero-v0.2.0.pt`, tạo `start.pt` và chạy `MAX_UPDATES=60`.
   - **Lưu để chạy tiếp phiên sau:** khi phiên xong, lưu `runs/ft_all_decks/last.pt` thành 1 Kaggle Dataset riêng; phiên sau **Add Data** dataset đó và sửa `RESUME_OVERRIDE` ở Cell 3 trỏ tới `last.pt` (giữ nguyên `NUM_ENVS * ROLLOUT_LEN`).
   - Cell 6 tự chạy **đối chứng A/B** giữa `v0.2.0` gốc và checkpoint mới trên cùng bộ seed, in bảng so sánh theo từng stake/deck, rồi xuất `net.bin`.

## Cách chạy trên Google Colab

1. Upload `kaggle_finetune.ipynb` lên Google Colab → **Runtime → Change runtime type → T4 GPU**.
2. Notebook tự mount Google Drive và lưu mọi file (`start.pt`, `last.pt`, `u*.pt`, `log.csv`, `net.bin`) vào `/content/drive/MyDrive/balatro-finetune`, nên phiên sau chỉ cần chạy lại là tự resume.

## Đưa `net.bin` mới về test trên app local

1. Sao lưu file cũ (tuỳ chọn):
   ```powershell
   Copy-Item "$env:USERPROFILE\.local\share\balatro-advisor\net.bin" "$env:USERPROFILE\.local\share\balatro-advisor\net.v0.2.0.bin"
   ```
2. Chép file `net.bin` mới tải từ Kaggle/Colab vào đúng vị trí:
   ```powershell
   Copy-Item "path\to\net.bin" "$env:USERPROFILE\.local\share\balatro-advisor\net.bin" -Force
   ```
3. Chỉ thay bản chính thức khi kết quả A/B trên cùng seed **không tụt** và bạn test thử trên các ván lưu local (không bao giờ upload file save cá nhân lên cloud) thấy ổn hơn.
