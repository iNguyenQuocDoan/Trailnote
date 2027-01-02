---
category: kiểm thử
---
# Lái app thật bằng script

Đã dùng ngày 2026-12-31 trên Windows 11 để thử `status` và `last_verified`. Không cần cài gói nào: Node 22 có sẵn `fetch` và `WebSocket`.

## Cách chạy
1. Chép ghi chú cần thử sang thư mục tạm. Đặt `TRAILNOTE_HOME` là một thư mục tạm khác, rồi chạy `trailnote init --name guitest --for code` trong bản sao.
2. Đặt `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333` và `WEBVIEW2_USER_DATA_FOLDER` là một thư mục tạm, rồi mở `target/debug/trailnote-app.exe`.
3. Lấy `webSocketDebuggerUrl` của mục `type: page` ở `http://127.0.0.1:9333/json`, nối WebSocket rồi gửi lệnh DevTools:
   - `Runtime.evaluate` với `awaitPromise` và `returnByValue` để bấm nút, điền ô, đọc trang. Gọi được thẳng `$`, `T`, `state` của `ui/app.js`.
   - `Page.captureScreenshot` để chụp màn hình.
   - `Emulation.setDeviceMetricsOverride` để thử cửa sổ hẹp, `Emulation.setEmulatedMedia` để thử nền tối.
4. Đọc lại file trong `.memory/` sau mỗi thao tác, không chỉ nhìn trang.
5. Hộp thoại hỏi là cửa sổ của Windows, lớp `#32770`, DevTools không thấy. Tìm bằng `EnumWindows` theo PID của app, lấy nút lớp `CCPushButton` qua UI Automation rồi gửi `BM_CLICK` (0xF5) tới nút. Nút không có `InvokePattern`.
6. Đặt `TEMP` và `TMP` riêng thì `trailnote.lock` cũng riêng. Giữ khoá file đó để xem app lúc đang chờ. Đặt `workspaces.tsv` chỉ đọc để thử lúc ghi danh sách dự án bị lỗi.

## Lỗi hay gặp
App thoát ngay lúc mở với `0x800700AA`, "The requested resource is in use": lần chạy trước bị `kill`, nên tiến trình `msedgewebview2.exe` còn sống và giữ `WEBVIEW2_USER_DATA_FOLDER`. Đóng app bằng `taskkill` không có `/F`, hoặc dùng thư mục mới cho mỗi lần chạy.
