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
Chỉ ghi việc có trên `main` mà chưa phát hành. Việc cũ hơn xem các bản phát hành và `git log`. Cách phát hành ở `RELEASING.md`.

- 2026-12-31: sửa ISSUE-014 tới ISSUE-017 và ISSUE-019. `README.md` tiếng Anh ghi đúng là MCP có công cụ sửa. Có test cho giao diện app, chạy trong CI.
- 2026-12-31: `read_note` có `heading` để đọc riêng một mục. `search_notes` ghi heading của từng dòng, nhiều nhất 10 ghi chú. Đã thử MCP trên ghi chú thật của 10 dự án và app thật trên Windows 11.
