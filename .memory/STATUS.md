---
category: tiến độ
---
# Status

<!-- Việc đang tới đâu. Sửa thẳng file này mỗi khi trạng thái đổi, không giữ lịch sử ở đây. Luật nghiệp vụ ghi ở REQUIREMENTS.md, lý do ghi ở DECISIONS.md. -->

- Cập nhật lần cuối: 2026-12-31

## In Progress
| Việc | Trạng thái | Đang chờ gì | Bước tiếp theo |
|------|------------|-------------|----------------|
| Phát hành 0.1.3 | Đang làm, chủ repo đã đồng ý ngày 2026-12-31. Đã đóng gói và thử gói trên máy | CI trên `23b4f2e` | Đủ bốn job xanh thì gắn tag `v0.1.3` vào đúng `23b4f2e`, làm tiếp bước 5 và 6 trong `RELEASING.md` |
| Cài thử `.mcpb` trong Claude Desktop | Đang làm | Chủ repo cài file trong app | Kiểm tra log và gọi tool trong Claude Desktop |
| Đăng lên awesome-mcp-servers | Tạm dừng | Danh sách chỉ nhận server đã có trang trên Glama; chủ repo thêm repo trên glama.ai | Soạn dòng mục "Knowledge & Memory", chủ repo duyệt rồi mới mở PR |

## Next
- Việc sẽ làm sau, theo thứ tự ưu tiên:
  1. Benchmark đọc cả bộ ghi chú so với đọc mục lục rồi mở đúng mục: số token và tỉ lệ trả lời đúng.
- Hoãn theo ý chủ repo ngày 2026-12-31, làm Windows trước: bản dựng sẵn cho macOS và Linux.

## Done
Chỉ ghi việc có trên `main` mà chưa phát hành. Việc cũ hơn xem các bản phát hành và `git log`. Cách phát hành ở `RELEASING.md`.

- 2026-12-31: sửa ISSUE-021 (hai lỗi ở form phân loại, tag, trạng thái của app). Tìm kiếm xếp ghi chú đáng tin hơn lên trước khi khớp ngang nhau. MCP ghi `last_verified` cạnh ghi chú.
- 2026-12-31: sửa ISSUE-014 tới ISSUE-017 và ISSUE-019. `README.md` tiếng Anh ghi đúng là MCP có công cụ sửa. Có test cho giao diện app, chạy trong CI.
- 2026-12-31: ghi chú có `status` và `last_verified`, xong giai đoạn 2 trong `docs/spec.md`. Sửa được trong app và bằng `trailnote tag`. `INDEX.md`, `list_notes`, `search_notes` ghi trạng thái, `check` báo giá trị sai.
- 2026-12-31: giới hạn dung lượng MCP trả về. Dòng dài hơn 300 ký tự chỉ hiện đoạn khớp, `read_note` trả nhiều nhất 20.000 ký tự mỗi lần rồi đọc tiếp bằng `offset`, tìm sai heading thì gợi ý nhiều nhất 10 heading. Ghi chú thật lớn nhất (19.453 ký tự) vẫn đọc trọn trong một lần.
- 2026-12-31: `read_note` có `heading` để đọc riêng một mục. `search_notes` ghi heading của từng dòng, nhiều nhất 10 ghi chú. `AGENTS.md` dặn đọc theo heading. Đã thử MCP trên ghi chú thật của 10 dự án và app thật trên Windows 11.
