---
category: quy ước
---
# Phát hành

Hỏi chủ repo trước khi tạo tag và release. Các bản đã phát hành và nội dung từng bản: https://github.com/iNguyenQuocDoan/Trailnote/releases

## Các bước
1. Đổi số phiên bản trong một commit `chore: release <bản>`: `Cargo.toml`, `Cargo.lock`, `README.md`, `README.vi.md`, `crates/trailnote-app/tauri.conf.json`, `mcpb/manifest.json`, `.claude-plugin/marketplace.json`, `plugins/trailnote/.claude-plugin/plugin.json`, `server.json`. Mẫu: `942d650`.
2. Chờ đủ sáu job CI xanh trên đúng commit sẽ gắn tag. Job macOS không được cấp máy thì xem ISSUE-010.
3. Build trên Windows bằng lệnh dưới đây trong Git Bash, thay `<tên>` bằng tên tài khoản Windows. Lệnh này giữ đường dẫn của máy build ngoài file exe (ISSUE-025). Không dùng biến `RUSTFLAGS`: nó làm mất `+crt-static` (ISSUE-024).

   ```
   cargo build --release --locked -p trailnote-cli -p trailnote-app -j 2 --config 'target.x86_64-pc-windows-msvc.rustflags=["--remap-path-prefix","C:\\Users\\<tên>=~"]'
   ```

   Trước khi đóng gói, `grep -a -c 'Users.<tên>' target/release/trailnote.exe target/release/trailnote-app.exe` phải ra 0 ở cả hai file. Rồi đóng gói từ `target/release/`:
   - `trailnote-<bản>-windows-x64.zip`: `trailnote.exe`, `trailnote-app.exe`, `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`.
   - `trailnote-<bản>-windows-x64.mcpb`: chép `target/release/trailnote.exe` vào `mcpb/server/`, rồi `npx @anthropic-ai/mcpb pack mcpb <file>`.
   - `SHA256SUMS.txt`: xuống dòng kiểu LF để `sha256sum -c` chạy được.
4. Trong `server.json`: `version`, link `.mcpb` và `fileSha256` phải khớp gói vừa đóng.
5. Đưa cả ba file lên release. Tải lại từ GitHub, so checksum, rồi thử CLI, MCP và app lấy từ chính các gói đó.
6. Đăng lên MCP Registry: `gh workflow run publish-mcp.yml`. Kiểm tra ở `registry.modelcontextprotocol.io/v0/servers?search=trailnote`: có bản mới, `isLatest: true`, `fileSha256` khớp.

`cargo` báo không thay được file exe thì xem ISSUE-002.

## Khi lời dặn trong AGENTS.md đổi
Chạy `trailnote sync --all` để các dự án đã đăng ký nhận lời dặn mới. Lệnh chỉ đổi mục Trailnote trong `AGENTS.md` và `INDEX.md`.

## Ảnh trong README
`docs/images/ghi-chu.png` chụp bằng app thật với dự án mẫu `shop-api`, `TRAILNOTE_HOME` riêng.
