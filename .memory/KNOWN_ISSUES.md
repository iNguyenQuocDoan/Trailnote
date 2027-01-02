---
category: lỗi đã gặp
---
# Known Issues

<!-- Ghi lỗi khó hoặc dễ tái diễn, để không phải dò lại lần nữa. Chỉ ghi nguyên nhân đã xác minh. Chưa rõ thì để Status: Open và ghi rõ đâu là giả thuyết. Chép khung dưới đây:

## ISSUE-001: Tên lỗi

- Date:
- Status: Open / Resolved / Reopened
- Severity:
- Affected: thành phần, phiên bản

### Problem
Triệu chứng, kèm thông báo lỗi nguyên văn.

### Steps to Reproduce
Các bước tái hiện.

### Expected / Actual
Kết quả mong đợi và kết quả thực tế.

### Root Cause
Nguyên nhân đã xác minh.

### Fix
Cách sửa và chỗ sửa.

### Prevention
Regression test hoặc kiểm tra nào chặn lỗi này quay lại.

### Links
Commit, pull request, log.
-->

## ISSUE-001: cargo hết bộ nhớ ảo khi build trailnote-app (trước là engram-app)

- Date: 2026-12-23
- Status: Resolved (có cách tránh)
- Severity: thấp, chỉ ảnh hưởng máy dev
- Affected: `cargo test --workspace` và `cargo clippy --workspace` trên Windows, crate `trailnote-app` (Tauri)

### Problem
Build song song làm rustc không mmap được file `.rlib` lớn:

```
failed to mmap file '...\libtauri-....rlib': The paging file is too small for this operation to complete. (os error 1455)
```

### Steps to Reproduce
Chạy `cargo test --workspace` hoặc `cargo clippy --workspace --all-targets` với số job mặc định trên máy này.

### Expected / Actual
Mong đợi build xong. Thực tế `engram-app` (tên cũ) báo `error[E0786]: found invalid metadata files`, các crate khác vẫn build được.

### Root Cause
Windows hết paging file khi nhiều rustc chạy cùng lúc, theo đúng thông báo lỗi. Không phải lỗi code.

### Fix
Chạy với một job: `cargo test --workspace -j 1`, `cargo clippy --workspace --all-targets -j 1`. Cả hai đều qua. Cách khác là tăng paging file của Windows (chưa thử).

### Prevention
Không có. Đây là giới hạn của máy.

## ISSUE-002: cargo không thay được file exe khi MCP đang chạy

- Date: 2026-12-24
- Status: Resolved (có cách tránh)
- Severity: thấp, chỉ ảnh hưởng máy dev
- Affected: `cargo install --path crates/trailnote-cli` (trước là `crates/engram-cli`), `cargo build --release` trên Windows

### Problem
```
error: failed to remove file `D:\Project-Port\agent-memory\target\release\engram.exe`
Caused by:
  Access is denied. (os error 5)
```

### Root Cause
Một phiên Claude Code khác chạy MCP thẳng từ `target/release/engram.exe` (MCP của một dự án khác, hai tiến trình). Windows khoá file exe đang chạy. Lỗi xảy ra trước khi chép sang `~/.cargo/bin`, nên bản cài vẫn là bản cũ.

### Fix
Cài bằng thư mục build riêng: `cargo install --locked --path crates/trailnote-cli -j 1 --target-dir <thư mục tạm>`. MCP của repo này chạy `~/.cargo/bin/trailnote.exe`, không chạy file trong `target/`. Ngày 2026-12-24 cấu hình MCP của dự án kia cũng đã đổi sang `~/.cargo/bin/trailnote.exe`.

Bản cài đang chạy cũng bị khoá như vậy, nhưng Windows cho đổi tên file exe đang chạy (thử 2026-12-30): build xong, chuyển `~/.cargo/bin/trailnote.exe` sang chỗ khác trên cùng ổ rồi cài. Không phải tắt phiên nào. Phiên đang mở vẫn chạy bản cũ tới khi mở lại.

### Prevention
Cấu hình MCP trỏ vào bản đã cài, không trỏ vào `target/`.

## ISSUE-003: tên Engram trùng với sản phẩm khác

- Date: 2026-12-24
- Status: Resolved
- Severity: trung bình, ảnh hưởng tìm kiếm và dễ bị nhầm
- Affected: tên repo, crate, lệnh, thư mục cấu hình, plugin

### Problem
`get-engram/engram` (Engram AI Inc, getengram.app) là dịch vụ bộ nhớ cho AI qua MCP, có từ 2026-04 và nằm trong danh mục connector của Claude. Crate `engram` trên crates.io thuộc một công cụ backup khác. GitHub còn ít nhất bốn dự án "engram memory" khác.

### Fix
Đổi tên thành Trailnote: crate `trailnote-core`, `trailnote-cli`, `trailnote-app`, lệnh `trailnote`, thư mục cấu hình `trailnote`, biến `TRAILNOTE_HOME`, dấu `<!-- trailnote:start -->`. Bản mới vẫn nhận `ENGRAM_HOME`, thư mục cấu hình `engram` (khi chưa có `trailnote`) và dấu `<!-- engram:start -->` (được thay bằng dấu mới khi sync).

### Prevention
Kiểm tra tên trên crates.io, npm và GitHub trước khi đặt tên dự án. Regression test: `registry::tests::the_old_engram_folder_is_used_until_a_trailnote_folder_exists`, `agents::tests::moves_a_section_written_by_engram`.

## ISSUE-004: agent trong Claude Code không tra ghi chú

- Date: 2026-12-24
- Status: Resolved
- Severity: trung bình, bộ nhớ có thể bị bỏ qua
- Affected: Claude Code (thử trên 2.1.226), plugin `trailnote@inguyenquocdoan`, `trailnote connect claude`

### Problem
Dự án tạm có `.memory/deploy.md`, cài plugin từ marketplace GitHub (scope local). Hỏi `claude -p --model haiku` "Deploy mất bao lâu, có được deploy thứ Sáu không?". Kết quả:
- Chỉ có plugin: đúng 2/3 lần.
- Thêm `CLAUDE.md` chứa `@AGENTS.md` (cách `connect` cũ): đúng 1/3 lần.

Lần sai thì không tra gì, hoặc đọc STATUS.md rồi kết luận sai. Không lần nào gọi tool MCP: Read có sẵn, còn tool MCP phải nạp qua ToolSearch.

### Root Cause
Claude Code 2.1.226 không đọc `AGENTS.md`. Phép thử: đặt một từ đánh dấu trong `AGENTS.md` thì Haiku và Sonnet đều không thấy, đặt trong `CLAUDE.md` thì thấy. Khi `AGENTS.md` đã được import, agent chỉ có lời dặn "đọc `.memory/INDEX.md` trước", và model nhỏ hay bỏ qua lời dặn đó. Plugin cũng không đưa gì vào ngữ cảnh lúc bắt đầu phiên.

### Fix
`connect_project` thêm cả `@.memory/INDEX.md` vào `CLAUDE.md`. Dự án đã kết nối từ trước chỉ được thêm dòng đó. Với bản đã cài: đúng 4/4 lần, lần nào cũng mở `deploy.md`. Thử trước đó bằng cách viết tay hai dòng import: cũng đúng 4/4. README nói rõ plugin không tự làm việc này.

### Prevention
Regression test: `claude::tests::a_project_connected_before_gets_only_the_index`, `claude::tests::creates_a_missing_claude_md`. Mỗi khi sửa `connect`, skill hay lời dặn trong `AGENTS.md`, chạy lại phép thử trên vài lần với Haiku.

## ISSUE-005: nhiều tiến trình cùng ghi thì mất dữ liệu

- Date: 2026-12-29
- Status: Resolved
- Severity: cao
- Affected: 0.1.1 trở về trước, mọi lệnh ghi file

### Problem
Đo trên bản 0.1.1, Windows 11:
- 8 lệnh `trailnote init` chạy cùng lúc: chỉ 5 dự án có trong `workspaces.tsv`, không báo lỗi.
- 6 MCP server cùng tạo ghi chú: 4/10 lượt `INDEX.md` thiếu ghi chú.
- Đọc ghi chú trong lúc `trailnote tag` ghi: 8/1938 lần thấy file dở dang.

### Root Cause
Đọc, sửa rồi ghi đè mà không có khoá giữa các tiến trình. `fs::write` cắt file về rỗng rồi mới ghi.

### Fix
`crates/trailnote-core/src/files.rs`: `lock()` khoá chung bằng một file trong thư mục tạm, `write()` ghi file tạm rồi đổi tên. Trên Windows, chương trình như Python mở file theo kiểu chặn đổi tên, nên `write()` thử lại tối đa 100 ms rồi mới ghi thẳng. Đo lại: 8/8 dự án, 0/10 lượt thiếu, 0/10398 lần đọc dở.

Còn lại: chương trình khác (editor, công cụ sửa file của agent) không dùng khoá này. Tiến trình có thư mục tạm riêng cũng vậy.

### Prevention
`files::tests`, và các test `*_at_the_same_time_*` trong `workspace.rs`, `registry.rs`. Đã bỏ khoá để kiểm chứng: đỏ 10/10 lượt.

## ISSUE-006: file dùng CRLF bị đổi kiểu xuống dòng

- Date: 2026-12-29
- Status: Resolved
- Severity: trung bình, gặp trên Windows khi `core.autocrlf=true`
- Affected: 0.1.1 trở về trước

### Problem
- App: mở ghi chú CRLF là bị coi như chưa lưu, chuyển ghi chú thì hiện cảnh báo, không đổi được tag, lưu thì cả file thành LF.
- `sync` chèn mục LF vào `AGENTS.md` CRLF, `tag` ghi frontmatter LF vào ghi chú CRLF.

### Root Cause
`<textarea>` đổi mọi xuống dòng thành `\n`, còn `isDirty` so với nội dung gốc trên ổ. `agents::upsert` và `Meta::render` luôn dùng `\n`.

### Fix
`toEditor`, `fromEditor` trong `ui/app.js`. `upsert` và `render` theo kiểu xuống dòng của file.

### Prevention
`workspace::tests::windows_line_endings_are_kept`. App chưa có test tự động, đã thử bằng app thật qua CDP.

## ISSUE-007: ghi chú bị từ chối nhưng vẫn để lại file

- Date: 2026-12-29
- Status: Resolved
- Severity: thấp
- Affected: `create_note` của MCP 0.1.1; `trailnote tag` với `category` dạng danh sách

### Problem
`create_note` có category hoặc tags sai thì báo lỗi nhưng file đã được tạo, gọi lại với giá trị đúng thì báo trùng tên. `trailnote tag` xoá khoá `category:` khi giá trị là danh sách YAML và để lại các dòng `- a`, làm hỏng frontmatter.

### Root Cause
Tạo file trước, kiểm tra category sau. Parser chỉ hiểu `category` một giá trị.

### Fix
`MetaChange::apply` kiểm tra và dựng nội dung trước khi ghi. `category` dạng danh sách được giữ nguyên, đặt category mới thì báo lỗi.

### Prevention
`mcp::tests::a_refused_note_leaves_nothing_behind`, `workspace::tests::a_category_written_as_a_list_is_not_broken`.

## ISSUE-008: agent ghi ý đang cân nhắc thành quyết định

- Date: 2026-12-29
- Status: Resolved (theo dõi khi đổi lời dặn)
- Severity: cao, ghi chú nói sai về dự án
- Affected: mục Trailnote trong `AGENTS.md`

### Problem
Người dùng nói "SQLite may be nicer. Update the project notes with what we know." Haiku sửa `ARCHITECTURE.md` thành đã dùng SQLite: lời dặn cũ 1/1 lần, bản nháp đầu của lời dặn theo bản chất thay đổi 5/6 lần.

### Root Cause
Lời dặn không nói một mong muốn thì chưa phải là đã duyệt.

### Fix
Thêm câu "A wish, a doubt or an idea still being weighed ('X may be nicer') is not". Đo lại 3 lần: 1 lần hỏi, 2 lần ghi là đang cân nhắc, không lần nào ghi thành quyết định. Quyết định người dùng nói đã duyệt vẫn được ghi ngay (1/1). Tra ghi chú kiểu ISSUE-004 đúng 3/3. Thêm ghi chú bằng công cụ sửa file thì có chạy `trailnote sync` 2/2.

### Prevention
`agents::tests::approval_depends_on_the_change_and_not_on_the_file`. Đổi lời dặn thì thử lại bằng `claude -p --model haiku --setting-sources project` trong dự án tạm, để quy tắc riêng trên máy không lẫn vào.

## ISSUE-009: thử `sync --all` mà quên `TRAILNOTE_HOME`

- Date: 2026-12-29
- Status: Resolved
- Severity: trung bình, sửa file của dự án khác
- Affected: người thử CLI trên máy có dự án thật

### Problem
Chạy `trailnote -w p1 sync --all` để thử mà chưa đặt `TRAILNOTE_HOME`. Lệnh ghi lại `AGENTS.md` của cả 10 dự án thật.

### Root Cause
Quên biến môi trường. Ngoài ra `conflicts_with` của clap không bắt được tuỳ chọn global đứng trước lệnh con, nên `-w` bị bỏ qua.

### Fix
Đã trả 9 dự án về đúng nội dung cũ từ bản sao. `-w` đi với `--all` giờ báo lỗi ở mọi vị trí.

### Prevention
Luôn `export TRAILNOTE_HOME=<thư mục tạm>` trước khi thử CLI, app hay MCP.

## ISSUE-010: CI đỏ sau 15 phút vì GitHub không cấp máy macOS

- Date: 2026-12-30
- Status: Open (có cách tránh)
- Severity: thấp, không phải lỗi code
- Affected: job `test (macos-latest)` trong `.github/workflows/ci.yml`

### Problem
Job macOS bị huỷ sau khoảng 15 phút, các job khác đều qua:

```
The job was not acquired by Runner of type hosted even after multiple attempts
```

Gặp ở các lượt `51496796952`, `51562671292`, `51605179988`, `52103606521`, `52502628622`, `52502664040`, `52794849666`, `52801886226`, `52805733769`.

### Root Cause
Hàng đợi máy macOS arm64 của GitHub quá tải. GitHub ghi kèm ở lượt chạy: "Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times."

### Fix
Xem lỗi bằng `gh run view <id>`. Đúng thông báo trên thì chạy lại job hỏng: `gh run rerun <id> --failed` (chưa thử). Các commit sau đó vẫn qua trên macOS.

### Prevention
Không ngăn được hẳn. Từ 2026-12-31 `ci.yml` có `paths-ignore` cho `.memory/**`, `docs/**` và `*.md` ở gốc repo, nên commit chỉ có tài liệu không chạy CI nữa (6 trong 9 lượt trên là loại này). Trước khi gắn tag thì chờ mọi job xanh trên đúng commit đó.

## ISSUE-011: tìm kiếm ra ghi chú không liên quan, gõ không dấu thì không ra

- Date: 2026-12-30
- Status: Resolved
- Severity: trung bình
- Affected: 0.1.1 trở về trước

### Problem
Ở một dự án thật, `hết RAM` ra `DECISIONS.md` vì khớp chữ `params`, `bo nho` không ra gì, ghi chú xếp theo tên file.

### Root Cause
So khớp chuỗi con ở bất kỳ vị trí nào, có dấu và không dấu là hai chữ khác nhau.

### Fix
`crates/trailnote-core/src/words.rs`: từ gõ không dấu thì so với bản bỏ dấu, từ có tối đa ba chữ cái phải nằm ở đầu một từ. `Workspace::search` xếp ghi chú có dòng khớp nhiều từ nhất lên trước.

### Prevention
`words::tests`, `workspace::tests::search_puts_the_best_note_first`.

## ISSUE-012: mẫu mới tạo không có `INDEX.md`

- Date: 2026-12-30
- Status: Resolved
- Severity: thấp
- Affected: `-w @template` và `-w @thesis` ở lần dùng đầu

### Root Cause
`open_template` chép ghi chú mẫu mà không ghi mục lục. `trailnote -w @thesis check` làm lộ ra.

### Prevention
`registry::tests::check_finds_nothing_in_new_templates_and_projects`.

## ISSUE-013: thử app thật làm đổi dự án và ngôn ngữ đã chọn của người dùng

- Date: 2026-12-30
- Status: Resolved (đã trả lại giá trị cũ)
- Severity: thấp
- Affected: người thử app qua CDP

### Root Cause
`TRAILNOTE_HOME` riêng không tách `localStorage` của app. Script đọc `localStorage` khi trang chưa tải xong, bị `SecurityError`, nên không có gì để trả lại.

### Prevention
Chờ trang có địa chỉ `tauri.localhost` rồi mới đọc, ghi lại `lang` và `project`, thử xong trả về. App ghi đè `project` mỗi lần mở một dự án, nên trả về là bước cuối. Cách gọn hơn, thử ngày 2026-12-31: đặt `WEBVIEW2_USER_DATA_FOLDER` sang một thư mục tạm thì app dùng `localStorage` riêng, không phải trả lại gì.

## ISSUE-014: ghi chú báo đã tạo nhưng không tìm lại được

- Date: 2026-12-31
- Status: Resolved (có từ 0.1.3)
- Severity: cao, agent tưởng đã lưu
- Affected: 0.1.2 trở về trước, `create_note` của MCP và **Ghi chú mới** trong app

### Problem
Tên như `target/deploy`, `node_modules/x`, `.draft/idea` thì báo "Created", nhưng `list_notes`, `search_notes`, `INDEX.md` không có, `check` cũng không báo. Trên Windows, `target./x` rơi vào đúng thư mục `target`.

### Root Cause
`markdown_files` bỏ qua thư mục ẩn, `target`, `node_modules`, kể cả bên trong `.memory/`. `create` không biết danh sách đó.

### Fix
`create` từ chối các thư mục này, dùng chung `is_skipped` với `markdown_files`. Quét 10 dự án của chủ repo: không ghi chú nào nằm trong các thư mục đó.

### Prevention
`workspace::tests::create_refuses_folders_that_are_not_listed`.

## ISSUE-015: tìm kiếm, tiêu đề và bộ chặn mật khẩu bỏ sót

- Date: 2026-12-31
- Status: Resolved (có từ 0.1.3)
- Severity: trung bình
- Affected: 0.1.2 trở về trước

### Problem
- `quokka?` hoặc cụm trong ngoặc kép không ra gì.
- Gõ có dấu không ra ghi chú lưu chữ và dấu tách rời (NFD, "Unicode tổ hợp").
- Tiêu đề lấy cả dòng `# ` trong khối code và trong `<!-- -->`.
- `create_note`, `edit_note` nhận `DB_PASSWORD=...` và token `npm_...`.

### Root Cause
Từ khoá chỉ được tách theo dấu cách. Chữ không được đưa về một dạng Unicode trước khi so. `doc_from` đọc mọi dòng. `secrets.rs` chưa có hai dạng này.

### Fix
`bare_word` bỏ dấu câu quanh từ, giữ `.env` và `#12`. `words::normalized` đưa về NFC bằng crate `unicode-normalization`. Tiêu đề dùng chung `check::visible_body`. Mật khẩu chỉ bị chặn khi biến viết hoa kết thúc bằng `PASSWORD` hoặc `PASSWD` và giá trị dài từ 8 ký tự, có cả chữ và số. 89 ghi chú thật: không cái nào bị chặn nhầm.

Còn lại: `password=...` viết thường và mật khẩu chỉ có chữ thì không bị chặn.

### Prevention
`words::tests::marks_match_however_they_are_stored`, `workspace::tests::punctuation_around_a_searched_word_is_ignored`, `workspace::tests::a_title_is_not_taken_from_code_or_comments`, `secrets::tests::finds_passwords_in_environment_variables`.

## ISSUE-016: app mất chữ đang gõ, hoặc ghi nội dung ghi chú này vào ghi chú khác

- Date: 2026-12-31
- Status: Resolved (có từ 0.1.3)
- Severity: cao, mất dữ liệu
- Affected: `trailnote-app` 0.1.2 trở về trước

### Problem
Câu trả lời của app về sau khi người dùng đã gõ tiếp hoặc mở thứ khác:
- Agent sửa ghi chú đang mở, người dùng gõ trong lúc app đọc lại: chữ vừa gõ mất, không có cảnh báo.
- Lưu A rồi mở B trước khi lưu xong: lần lưu sau ghi nội dung của B vào file A.
- Tương tự khi mở ghi chú, đổi category, nhập file, kiểm tra ghi chú, đổi dự án.

### Root Cause
Các hàm trong `ui/app.js` kiểm tra `isDirty()` hoặc lấy `state.note` trước `await`, rồi sau `await` vẽ lại khung soạn thảo hoặc gán `state.note` mà không xem người dùng còn ở chỗ cũ không.

### Fix
Sau `await`, hàm làm việc với ghi chú đang mở so `state.note` với lúc bắt đầu. Hàm mở trang khác lấy số từ `newMove()` và chỉ vẽ khi số đó còn là số cuối. `leaveNote()` xoá khung soạn thảo ngay khi rời ghi chú. Thêm hàm `async` mới trong `app.js` thì theo cách này.

### Prevention
`crates/trailnote-app/tests/ui.test.mjs`: 15 test, `app.js` cũ đỏ 13. Đã thử app thật bằng cách giữ câu trả lời IPC lại qua CDP `Fetch`: bản cũ đúng 4/14 ca, bản mới 14/14.

## ISSUE-017: không lấy được khoá thì vẫn ghi, file bị chặn thì để lại file tạm

- Date: 2026-12-31
- Status: Resolved (có từ 0.1.3)
- Severity: trung bình
- Affected: 0.1.2

### Problem
- Thư mục tạm không dùng được thì mọi lệnh vẫn ghi mà không có khoá, không báo gì. Các tiến trình lại ghi đè lên nhau như ISSUE-005.
- File bị chương trình khác chặn giữa lúc ghi: lệnh báo lỗi nhưng để lại `.<tên>.<pid>.tmp` trong `.memory/`.

### Root Cause
`files::lock()` trả về `None` khi lỗi và nơi gọi bỏ qua. `files::write()` không dọn file tạm khi bước ghi thẳng không mở được file.

### Fix
`lock()` trả về lỗi, và các lệnh lấy khoá trước khi tạo file nên không để lại gì dở dang. Khi phải ghi thẳng, file tạm chỉ bị xoá sau khi nội dung mới đã xuống đĩa. Ghi dở mà lỗi thì thông báo ghi đường dẫn file tạm chứa đủ nội dung mới.

Vẫn dùng một khoá chung cho mọi dự án: chưa thấy ai phải chờ, và đổi tên khoá thì bản mới không còn chờ các tiến trình 0.1.2 đang chạy.

### Prevention
`crates/trailnote-cli/tests/writes.rs` chạy nhiều tiến trình `trailnote` thật, bỏ khoá thì đỏ 3/3 lượt. `files::tests::a_file_that_gets_blocked_keeps_its_text`.

## ISSUE-018: build ở worktree thứ hai làm đầy ổ D

- Date: 2026-12-31
- Status: Resolved (có cách tránh)
- Severity: trung bình, chỉ ảnh hưởng máy dev
- Affected: máy của chủ repo, ổ D còn khoảng 3,3 GB trống

### Problem
```
There is not enough space on the disk. (os error 112)
```

### Root Cause
Worktree mới có thư mục `target` riêng. Build debug cả `trailnote-app` rồi build release dở đã chiếm 3,3 GB.

### Fix
Xoá worktree sau khi nhánh đã vào `main`.

### Prevention
Làm ở worktree thì đặt `CARGO_TARGET_DIR` sang ổ C, xong thì xoá.

## ISSUE-019: đóng cửa sổ app thì mất chữ chưa lưu

- Date: 2026-12-31
- Status: Resolved (có từ 0.1.3)
- Severity: cao, mất dữ liệu
- Affected: `trailnote-app` 0.1.2 trở về trước

### Root Cause
App chỉ hỏi khi chuyển ghi chú. Không có gì xử lý lúc cửa sổ được yêu cầu đóng.

### Fix
`onCloseRequested` trong `ui/app.js` gọi `confirmLeave()`. Tauri đóng cửa sổ bằng `destroy` sau khi có câu trả lời, nên `capabilities/default.json` cần `core:window:allow-destroy`. Thiếu quyền này thì cửa sổ không đóng được.

### Prevention
Hai test `closing the window ...` trong `ui.test.mjs`. Test này không thấy được lỗi thiếu quyền, nên đổi phần này thì phải thử đóng app thật. Giả lập nút X thì gửi `WM_SYSCOMMAND` với `SC_CLOSE` tới cửa sổ có tiêu đề `Trailnote`. Gửi `WM_CLOSE` tới mọi cửa sổ của tiến trình thì app treo.

## ISSUE-020: MCP trả về cả dòng dài và cả danh sách heading

- Date: 2026-12-31
- Status: Resolved (có từ 0.1.3)
- Severity: trung bình, tốn ngữ cảnh của agent
- Affected: `search_notes`, `read_note` 0.1.2 trở về trước

### Root Cause
`search_notes` giới hạn số ghi chú và số dòng nhưng không giới hạn độ dài dòng: một dòng log 120.000 ký tự thì trả về đủ 120.000 ký tự. `read_note` không có giới hạn. Tìm sai heading thì trả về mọi heading, gồm cả `Fix`, `Root Cause` bị trùng nên có hỏi lại cũng không đọc được.

### Fix
`excerpt` trong `words.rs` lấy đoạn 300 ký tự có nhiều từ khớp nhất. `part` trong `mcp.rs` trả nhiều nhất 20.000 ký tự và ghi `offset` để đọc tiếp. `section` trong `sections.rs` gợi ý nhiều nhất 10 heading đọc được, gần với từ cần tìm nhất.

### Prevention
Các test `search_shows_the_part_of_a_long_line_*`, `read_section_lists_*`, `a_long_note_is_read_in_parts`.

## ISSUE-021: form phân loại, tag, trạng thái trong app không theo kịp file

- Date: 2026-12-31
- Status: Resolved (có từ 0.1.3)
- Severity: cao, đổi sai trạng thái ghi chú mà không báo
- Affected: `trailnote-app` trên `main` từ `ea4bbcc` với trạng thái và ngày kiểm tra

### Problem
- Gõ `status: outdated` vào phần chữ, lưu, rồi thêm tag bằng form: trạng thái về lại `active`.
- Chọn trạng thái trong form mà chưa bấm cập nhật, agent sửa file: lựa chọn mất.

### Root Cause
`applyMeta` so form với `state.note.doc`. `saveNote` thay `doc` mà không thay form, nên ô cũ bị coi là thay đổi của người dùng. `onMemoryChanged` và `reloadNote` thì dựng lại cả form từ `doc` mới.

### Fix
`updateMeta` trong `ui/app.js` chạy mỗi khi `doc` đổi. Ô chưa đụng tới thì theo file, ô đã chọn thì giữ. Tag được gộp: giữ tag agent vừa thêm, vẫn thêm và bỏ đúng tag người dùng đã sửa.

### Prevention
Các test `details ...` trong `ui.test.mjs`. Đã thử trên app thật ở Windows 11. Gán `updateMeta = () => {}` trong trang thì cả hai lỗi hiện lại.

## ISSUE-022: tìm kiếm chọn ghi chú dài có đủ từ nằm rải rác, bỏ qua ghi chú đúng

- Date: 2026-12-31
- Status: Open (đã sửa phần tìm kiếm từ 0.1.4; agent vẫn có lúc trả lời sai)
- Severity: trung bình, agent trả lời sai mà vẫn chắc chắn
- Affected: `search_notes`, `trailnote search`, 0.1.3 trở về trước

### Problem
Hỏi "Mở app để thử thì nó thoát ngay, báo tài nguyên đang được dùng": sai 3/4 lượt benchmark (Haiku 1/2, Sonnet 2/2). Câu trả lời nằm ở `APP_TESTING.md`, agent lại lấy nguyên nhân của ISSUE-002.

### Steps to Reproduce
Trên ghi chú ở `9cdfccd`: `trailnote search tài nguyên đang được dùng` chỉ ra `KNOWN_ISSUES.md`. `trailnote search resource in use` và `trailnote search app thoát ngay` ra đúng `APP_TESTING.md`.

### Root Cause
Ghi chú đúng chép lỗi bằng tiếng Anh nên thiếu từ tiếng Việt. `KNOWN_ISSUES.md` dài, có đủ các từ nhưng ở những dòng khác nhau, nên được coi là khớp mọi từ và không có gợi ý ghi chú gần đúng.

### Fix
`search` tính xem các từ có ở cùng một chỗ không (`most_together` trong `sections.rs`): một heading, chữ của các mục cha, và các mục con nếu chúng không chia nhỏ thêm. Ghi chú chỉ có các từ nằm rải rác không loại ghi chú khác nữa: tối đa ba ghi chú có ít nhất nửa số từ ở cùng một chỗ được trả về kèm. MCP và CLI báo khi không ghi chú nào có đủ từ ở một chỗ, và khuyên tìm bằng từ khác, như thông báo lỗi nguyên văn.

Đo ngày 2027-01-02 trên ghi chú ở `9cdfccd`:
- 87 lượt tìm agent từng gõ trong benchmark: ghi chú đúng có trong kết quả 77 lượt, trước là 72.
- Câu `app-exits`, 12 lượt mỗi mô hình mỗi bản: bản cũ đúng 23/24, bản mới 22/24. Không thấy khác biệt, và tỉ lệ sai 3/4 ở trên là do mẫu nhỏ. Số lượt gọi trung bình giảm từ 3,8 xuống 2,5 (Haiku) và từ 4,3 xuống 2,9 (Sonnet).
- Cả bộ câu hỏi: Haiku 35/40 như cũ, Sonnet 40/40 (trước 38/40).

Còn lại:
- Ghi chú không có từ nào chung với câu tìm thì vẫn không ra. Tìm kiếm khớp theo từ, không theo nghĩa. Ghi lỗi bằng thông báo gốc thì thêm một câu tả triệu chứng bằng ngôn ngữ của ghi chú.
- Một mục được đoán theo cấu trúc heading. Nhiều lỗi nằm chung dưới một heading nhóm thì bị coi là một chỗ. Mục có mục con chia nhỏ thêm thì bị coi là nhiều chỗ.

### Prevention
Các test `search_does_not_let_scattered_words_hide_a_better_note`, `an_entry_with_its_subsections_is_one_place`, `near_misses_do_not_crowd_out_the_note_with_every_word`, `a_search_for_two_words_does_not_list_every_note_with_one`. Câu `app-exits` trong `bench/questions.json`.

## ISSUE-023: gỡ dự án thì mất chữ chưa lưu

- Date: 2027-01-02
- Status: Resolved (từ 0.1.4)
- Severity: cao, mất chữ người dùng đã gõ
- Affected: `trailnote-app` 0.1.3 trở về trước

### Problem
- Còn dự án khác: app gỡ xong mới hỏi bỏ thay đổi. Chọn "Ở lại" thì chữ vẫn trên màn hình nhưng không lưu được, app báo `invalid args project for command save_note`.
- Gỡ dự án cuối cùng: chữ chưa lưu mất luôn, không hỏi.

### Root Cause
`forgetProject` không gọi `confirmLeave`. Nó gán `state.project = null` rồi mới gọi `loadProjects`. Câu hỏi chỉ hiện nhờ `openProject`, còn `showNoProject` xoá ô soạn thảo mà không hỏi.

### Fix
`forgetProject` hỏi trước khi gỡ. Trong lúc gỡ, cả trang bị khoá bằng `inert`. Gỡ xong mới dọn ô soạn thảo, nên gỡ lỗi thì chữ vẫn còn và vẫn lưu được.

### Prevention
Các test `removing a project ...`, `removing the last project ...`, `nothing can be typed ...`, `unsaved text is kept when its project could not be removed` trong `ui.test.mjs`. Đã thử trên app thật ở Windows 11, và chạy lại hàm cũ trong app thì cả hai lỗi hiện ra.

## ISSUE-024: trailnote.exe không chạy trên Windows chưa có Visual C++ Runtime

- Date: 2027-01-02
- Status: Resolved (từ 0.1.4)
- Severity: cao, CLI và MCP server không khởi động được
- Affected: `trailnote.exe` trong gói phát hành từ 0.1.0 tới 0.1.3

### Problem
Máy không có `VCRUNTIME140.dll` thì chương trình thoát ngay với mã `0xC0000135` (`STATUS_DLL_NOT_FOUND`). Máy của chủ repo có sẵn DLL này nên thử gói phát hành ở đây không thấy lỗi.

### Steps to Reproduce
Mô phỏng: chép file exe, đổi tên DLL trong file thành một tên không có thật (`VCRUNTIME14X.dll`) rồi chạy. Chưa thử trên một máy Windows thật sự thiếu DLL.

### Root Cause
Rust trên Windows mặc định liên kết động với runtime C. `trailnote-app.exe` không bị, bảng import của nó không có DLL này.

### Fix
`target-feature=+crt-static` trong `.cargo/config.toml`. Bản release của CLI và app build lại không còn cần DLL này. Đã chạy thử CLI, MCP và mở app. Người chưa có bản mới thì cài Visual C++ Redistributable x64 của Microsoft.

### Prevention
Một bước trong `ci.yml` trên Windows báo đỏ khi file exe cần `VCRUNTIME140`. Chạy bước đó trên file exe của 0.1.3 thì đỏ.

## ISSUE-025: file exe phát hành chứa đường dẫn của máy build

- Date: 2027-01-02
- Status: Resolved (từ 0.1.4)
- Severity: thấp, lộ tên tài khoản Windows
- Affected: cả hai file exe của 0.1.3. Các bản trước chưa kiểm tra

### Root Cause
Rust ghi đường dẫn mã nguồn của thư viện vào thông báo lỗi, nên file có `C:\Users\<tên>\.cargo\...`.

### Fix
Build bản phát hành bằng lệnh dưới đây, thay `<tên>` bằng tên tài khoản. Không dùng biến `RUSTFLAGS`: nó thay hẳn `.cargo/config.toml`, làm mất `+crt-static` và ISSUE-024 quay lại.

```
cargo build --release --locked -p trailnote-cli -p trailnote-app -j 2 --config 'target.x86_64-pc-windows-msvc.rustflags=["--remap-path-prefix","C:\\Users\\<tên>=~"]'
```

Build lại từ đầu mất khoảng 18 phút với `-j 2` trên máy này.

### Prevention
Trước khi đóng gói: `grep -a -c 'Users.<tên>' target/release/*.exe` phải ra 0.
