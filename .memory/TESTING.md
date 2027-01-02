---
category: kiểm thử
---
# Testing

<!-- QA và dev viết. Đọc trước khi viết hoặc sửa test. -->

## Commands
- Toàn bộ test: `cargo test --workspace -j 1`. Máy này hết paging file nếu chạy song song (KNOWN_ISSUES ISSUE-001).
- Một test: `cargo test -p trailnote-cli mcp::tests::handshake_and_tool_list`
- Test giao diện app (Node 22, không cần cài gói): `node --test crates/trailnote-app/tests/ui.test.mjs`
- Lint: `cargo clippy --workspace --all-targets -j 1`
- CI (`.github/workflows/ci.yml`): test `trailnote-core` và `trailnote-cli` trên Windows, macOS, Linux; chạy test giao diện và build `trailnote-app` cũng trên ba hệ đó. Không chạy khi commit chỉ đổi `.memory/`, `docs/` hoặc file `.md` ở gốc repo.

## Layout
- Unit test: module `tests` ở cuối từng file trong `crates/*/src/`.
- Integration test: `crates/trailnote-cli/tests/writes.rs` chạy nhiều tiến trình `trailnote` thật. `crates/trailnote-app/tests/ui.test.mjs` chạy `ui/app.js` với trang giả, giữ câu trả lời của app lại để thử lúc nó về muộn. MCP được thử bằng cách gửi JSON-RPC vào `trailnote mcp` qua stdin.
- Fixtures, dữ liệu mẫu: thư mục tạm bằng `tempfile`.

## What To Test
- Mỗi thay đổi có logic: happy path, unhappy path, edge case.
- Mỗi lỗi đã sửa: một regression test, ghi tên test vào KNOWN_ISSUES.md.
- Acceptance criteria trong REQUIREMENTS.md là nguồn cho test nghiệp vụ.

## Rules
- Test kiểm tra hành vi, không kiểm tra chi tiết cài đặt.
- Test đỏ thì tìm nguyên nhân. Không sửa test cho xanh, không bỏ qua hay xoá test đỏ.
- Test không phụ thuộc thứ tự chạy, giờ hệ thống hay mạng ngoài.

## Test Cases
<!-- Test thủ công hoặc kịch bản E2E, mỗi kịch bản một mục:

### TC-001: Tên
- Liên quan: US-xxx, ISSUE-xxx
- Điều kiện trước:
- Các bước:
- Kết quả mong đợi:
-->

## Known Gaps
- `ui.test.mjs` không kiểm tra bố cục, CSS và phần Rust của app. Thử tay: chạy `target/debug/trailnote-app.exe` rồi bấm. Script click và chụp màn hình từng dùng không còn trên máy.
- Trên macOS và Ubuntu, app mới được thử trên máy của GitHub, cách chạy ở `APP_TESTING.md`. Hộp thoại chọn thư mục của hệ điều hành mới được giả lập, chưa thử thật.
- Plugin thử bằng `claude -p --plugin-dir plugins/trailnote` trong một dự án tạm.
