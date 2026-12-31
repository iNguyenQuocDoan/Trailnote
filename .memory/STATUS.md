---
category: tiến độ
---
# Status

<!-- Việc đang tới đâu. Sửa thẳng file này mỗi khi trạng thái đổi, không giữ lịch sử ở đây. Luật nghiệp vụ ghi ở REQUIREMENTS.md, lý do ghi ở DECISIONS.md. -->

- Cập nhật lần cuối: 2026-12-31

## In Progress
| Việc | Trạng thái | Đang chờ gì | Bước tiếp theo |
|------|------------|-------------|----------------|
| Cài thử `.mcpb` trong Claude Desktop | Đang làm | Chủ repo cài file trong app | Kiểm tra log và gọi tool trong Claude Desktop |
| Đăng lên awesome-mcp-servers | Tạm dừng | Danh sách chỉ nhận server đã có trang trên Glama; chủ repo thêm repo trên glama.ai | Soạn dòng mục "Knowledge & Memory", chủ repo duyệt rồi mới mở PR |

## Next
- Việc sẽ làm sau, theo thứ tự ưu tiên:
  1. Bản dựng sẵn cho macOS và Linux. Hiện chỉ có Windows.
  2. Phần còn lại của giai đoạn 2 trong `docs/spec.md`: `status`, `last_verified`. Chưa viết code.

## Done
- Việc đã xong, kèm ngày và link:
- 2026-12-23: annotation cho 4 tool MCP (`list_notes`, `search_notes`, `read_note` chỉ đọc; `create_note` ghi nhưng không ghi đè). Đã push `main` (`5e3143f`).
- 2026-12-23: license `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`, `license.workspace` trong 3 crate). Đã push `main` (`0c56e07`).
- 2026-12-24: CONVENTIONS.md và TESTING.md điền theo cấu hình chủ repo xác nhận.
- 2026-12-24: MCP `trailnote` cho Claude Code ở repo này, scope local (`~/.claude.json`), chạy `~/.cargo/bin/trailnote.exe mcp --root D:/Project-Port/agent-memory`. Cài lại bằng `cargo install --locked --path crates/trailnote-cli -j 1` khi đổi code MCP.
- 2026-12-24: `create_note` qua MCP từ chối nội dung giống token, key, JWT, private key, mật khẩu trong URL (`crates/trailnote-core/src/secrets.rs`). Commit `0d6eac0`.
- 2026-12-24: plugin Claude Code ở `plugins/trailnote/` (MCP + skill `project-memory`), repo là marketplace `inguyenquocdoan`. Đã thử bằng `claude -p --plugin-dir` trong dự án tạm: gọi được `list_notes` và `read_note`. Commit `3b52ccc`.
- 2026-12-24: giai đoạn 1 (`docs/spec.md`) merge vào `main` (`a31aea3`) và push cùng các commit trên. 50 test qua.
- 2026-12-24: đổi tên Engram thành Trailnote (commit `1e02d8a`), repo GitHub thành iNguyenQuocDoan/Trailnote (link cũ tự chuyển hướng), mô tả mới, 18 topic. CI xanh cả Windows, Ubuntu, macOS.
- 2026-12-24: release v0.1.0 (https://github.com/iNguyenQuocDoan/Trailnote/releases/tag/v0.1.0): `trailnote-0.1.0-windows-x64.zip` gồm `trailnote.exe`, `trailnote-app.exe`, license, README; `SHA256SUMS.txt` (LF, `sha256sum -c` qua).
- 2026-12-24: extension Claude Desktop `trailnote-0.1.0-windows-x64.mcpb` (manifest ở `mcpb/manifest.json`, đóng gói bằng `npx @anthropic-ai/mcpb pack mcpb <file>` sau khi chép `target/release/trailnote.exe` vào `mcpb/server/`), đã đưa lên release v0.1.0. Đã thử chạy lệnh trong manifest sau khi giải nén. Chưa cài thử trong Claude Desktop. `server.json` qua `mcp-publisher validate`.
- 2026-12-24: đăng `io.github.iNguyenQuocDoan/trailnote` 0.1.0 lên MCP Registry (`mcp-publisher login github` rồi `publish`). API `registry.modelcontextprotocol.io/v0/servers?search=trailnote` trả về bản này, `status: active`. Bản mới thì sửa `version`, link `.mcpb` và `fileSha256` trong `server.json` rồi `publish` lại.
- 2026-12-24: README (cả hai bản) có mục "Why not just CLAUDE.md?", so sánh thêm với basic-memory. Chụp lại `docs/images/ghi-chu.png` bằng app thật (tiêu đề Trailnote, dự án mẫu `shop-api` trong `TRAILNOTE_HOME` riêng).
- 2026-12-24: thử plugin từ marketplace GitHub: cài được, MCP kết nối, skill nạp; agent không chắc tra ghi chú (ISSUE-004). Đã sửa: `connect claude` import thêm `@.memory/INDEX.md`, Haiku đúng 4/4. Đã gỡ plugin và marketplace sau khi thử.
- 2026-12-27: app có tiếng Anh và tiếng Việt (`crates/trailnote-app/ui/i18n.js`), 8 ghi chú mẫu viết bằng tiếng Anh, hướng dẫn tiếng Anh `docs/guide.md`. Đã thử app thật trên Windows ở cả hai ngôn ngữ, hộp thoại của hệ điều hành thì giả lập.
- 2026-12-29: release v0.1.1 (https://github.com/iNguyenQuocDoan/Trailnote/releases/tag/v0.1.1), tag ở `4a58e73`: zip, `.mcpb`, `SHA256SUMS.txt`. Tải lại từ GitHub, checksum khớp. Đã thử CLI, MCP và app lấy từ chính các gói này trên Windows 11 (tìm, sửa, lưu, từ chối ghi đè file bị sửa bên ngoài, hai ngôn ngữ). Chưa thử hộp thoại chọn thư mục của hệ điều hành.
- 2026-12-29: thêm ghi chú mẫu `EDGE_CASES.md` (tiếng Anh, commit `524443c`), mẫu gốc thành 9 file, dự án mới nhận 8. Đã thử `trailnote init` với bản build từ `main`. Có trong 0.1.2.
- 2026-12-29: quyền sửa ghi chú xét theo bản chất thay đổi thay cho tên file (`agents.rs`, `RULES.md` mẫu, skill, `docs/spec.md` mục 1.4). MCP có thêm `edit_note`. Tìm kiếm gợi ý ghi chú gần nhất khi không có ghi chú nào đủ từ, dòng khớp nhiều từ nhất lên trước. `trailnote sync --all`. `init` nhắc chạy `connect claude`. Sửa ISSUE-005 tới ISSUE-008. Cần Rust 1.89. Đã thử CLI, MCP và app thật trên Windows 11. Có trong 0.1.2.
- 2026-12-30: thêm dự án mới thì hỏi dùng để viết code, khoá luận hay cả hai (app và `trailnote init`, bỏ qua câu hỏi bằng `--for`). Mẫu thứ hai cho khoá luận ở `template-thesis/`, sửa bằng `-w @thesis`. Dự án đã có ghi chú thêm được bộ còn thiếu bằng nút trong app hoặc `--for`. Đã thử CLI trong console thật và app thật trên Windows 11, hộp thoại của hệ điều hành thì giả lập. Có trong 0.1.2.
- 2026-12-30: lệnh `trailnote check` và nút **Kiểm tra ghi chú** trong app (`crates/trailnote-core/src/check.rs`). Tìm kiếm không dấu, ghi chú khớp nhất lên trước (ISSUE-011). Mẫu mới có `INDEX.md` (ISSUE-012). Đã chạy `check` trên 10 dự án thật: ra 3 lỗi, đều thật, ở một dự án. Đã thử app thật trên Windows 11 ở cả hai ngôn ngữ. Có trong 0.1.2.
- 2026-12-31: đăng 0.1.1 lên MCP Registry bằng `.github/workflows/publish-mcp.yml` (OIDC, không cần `mcp-publisher login github`). API trả về 0.1.1, `isLatest: true`, `fileSha256` khớp. Bản sau: đưa `.mcpb` lên release, sửa `version`, link và `fileSha256` trong `server.json`, push, rồi `gh workflow run publish-mcp.yml`.
- 2026-12-31: release v0.1.2 (https://github.com/iNguyenQuocDoan/Trailnote/releases/tag/v0.1.2), tag ở `942d650`: zip, `.mcpb`, `SHA256SUMS.txt`. Tải lại từ GitHub, checksum khớp. Đã thử CLI, MCP và app lấy từ chính các gói này trên Windows 11. CI của `942d650` xanh ở Windows, Ubuntu và app; job macOS chưa được cấp máy lúc phát hành (ISSUE-010), nên `check` và tìm kiếm mới chưa chạy test trên macOS. Đã chạy và qua ngày 2026-12-31 ở `00bf617`, code giống hệt 0.1.2. Chủ repo yêu cầu phát hành khi đã biết việc này.
- 2026-12-31: 0.1.2 đã lên MCP Registry bằng `publish-mcp.yml`, `isLatest: true`, `fileSha256` khớp.
- 2026-12-31: `trailnote sync --all` trên 10 dự án của chủ repo: 9 dự án đổi mục Trailnote trong `AGENTS.md`, chữ ngoài mục giữ nguyên.
- 2026-12-31: sửa ISSUE-014 và ISSUE-015, sửa `README.md` tiếng Anh còn ghi MCP không có công cụ sửa. Đã thử CLI, MCP và app thật trên Windows 11 ở cả hai ngôn ngữ. Có trên `main`, chưa phát hành.
- 2026-12-31: sửa ISSUE-016 (app mất chữ đang gõ, ghi nhầm ghi chú) và ISSUE-017 (ghi khi không có khoá). Có test cho giao diện app, chạy trong CI. Test MCP báo đỏ khi README hoặc `mcpb/manifest.json` thiếu tên công cụ. Đã thử app thật trên Windows 11. Có trên `main`, chưa phát hành.
