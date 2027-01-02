---
category: tiến độ
---
# Status

<!-- Việc đang tới đâu. Sửa thẳng file này mỗi khi trạng thái đổi, không giữ lịch sử ở đây. Luật nghiệp vụ ghi ở REQUIREMENTS.md, lý do ghi ở DECISIONS.md. -->

- Cập nhật lần cuối: 2027-01-02

## In Progress
| Việc | Trạng thái | Đang chờ gì | Bước tiếp theo |
|------|------------|-------------|----------------|
| Cài thử `.mcpb` trong Claude Desktop | Đang làm | Chủ repo cài file trong app | Kiểm tra log và gọi tool trong Claude Desktop |
| Đăng lên awesome-mcp-servers | Tạm dừng | Danh sách chỉ nhận server đã có trang trên Glama; chủ repo thêm repo trên glama.ai | Soạn dòng mục "Knowledge & Memory", chủ repo duyệt rồi mới mở PR |

## Next
- Việc sẽ làm sau, theo thứ tự ưu tiên:
  1. Hai điểm yếu benchmark làm lộ ra: ISSUE-022, và Haiku trả lời "không có trong ghi chú" mà chưa tra (4/40 lượt).
- Hoãn theo ý chủ repo ngày 2026-12-31, làm Windows trước: bản dựng sẵn cho macOS và Linux.

## Done
Chỉ ghi việc có trên `main` mà chưa phát hành. Việc cũ hơn xem các bản phát hành và `git log`. Cách phát hành ở `RELEASING.md`.

- 2027-01-02: gỡ dự án thì hỏi trước khi bỏ chữ chưa lưu (ISSUE-023).
- 2026-12-31: benchmark trong `bench/`, kết quả ở `docs/benchmark.md`. Qua MCP, ngữ cảnh ít hơn nạp cả bộ 71% (Haiku) và 77% (Sonnet), đúng 35/40 và 38/40 so với 40/40.
