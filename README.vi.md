# Trailnote

[![CI](https://github.com/iNguyenQuocDoan/Trailnote/actions/workflows/ci.yml/badge.svg)](https://github.com/iNguyenQuocDoan/Trailnote/actions/workflows/ci.yml) [![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#giấy-phép)

[English](README.md) | Tiếng Việt

Công cụ quản lý bộ nhớ cho AI agent (Claude Code, Codex, Cursor...), viết bằng Rust. Không cần tài khoản, không có gì rời khỏi máy.

Trước tháng 12/2026 dự án tên là Engram. Nó không liên quan tới dịch vụ trên cloud cùng tên.

Mỗi project giữ bộ nhớ của mình trong thư mục `.memory/` dưới dạng file Markdown thường. Không có database: file `.md` là nguồn dữ liệu duy nhất. Có thể đọc, sửa, commit bằng git hay xóa bộ nhớ mà không cần Trailnote.

![Trailnote đang mở một ghi chú](docs/images/ghi-chu.png)

Có ba cách dùng: ứng dụng desktop `trailnote-app`, dòng lệnh `trailnote`, và MCP server (`trailnote mcp`) để agent gọi thẳng. Tất cả đọc ghi cùng các file, dùng chung danh sách dự án.

Hướng dẫn sử dụng từng bước: [docs/huong-dan.md](docs/huong-dan.md).

Dùng hằng ngày trên Windows 11. Trên macOS và Ubuntu, app desktop mới được thử trên máy của GitHub: mở, sửa, lưu ghi chú, nhận thay đổi của agent, gỡ dự án và đóng cửa sổ.

## Sao không dùng CLAUDE.md?

Vẫn dùng CLAUDE.md được. Trailnote lo phần CLAUDE.md không làm:

- **CLAUDE.md được nạp nguyên file vào mọi phiên.** Nó hợp với một trang luật cố định. Quyết định, nguyên nhân lỗi và tiến độ tích lại qua nhiều tháng thì không nhét vừa. Trailnote để mỗi ghi chú một file, kèm mục lục, nên agent chỉ mở những ghi chú việc đang làm cần tới. Trên ghi chú của chính repo này, Sonnet 5 trả lời đúng 38/40 câu với khoảng 3.900 token trong ngữ cảnh. Nạp hết ghi chú thì đúng 40/40, tốn khoảng 17.400 token. Xem [benchmark](docs/benchmark.md) (tiếng Anh).
- **Auto memory của Claude Code nằm trên máy bạn, ngoài repo.** Người khác trong nhóm và CI không thấy. `.memory/` được commit cùng code, nên cả nhóm đọc cùng một bộ ghi chú và duyệt thay đổi trong pull request.
- **CLAUDE.md chỉ dành cho Claude Code.** `.memory/` là Markdown thường kèm một đoạn trong `AGENTS.md`, nên Codex, Cursor và các agent khác đọc chung.

[basic-memory](https://github.com/basicmachines-co/basic-memory) cũng lưu bộ nhớ dạng Markdown trên máy. Nó gom thành một kho kiến thức, mặc định ở `~/basic-memory`, có tìm theo nghĩa và đồ thị liên kết, và chia sẻ cho nhóm qua dịch vụ cloud trả phí. Trailnote giữ bộ nhớ riêng trong từng repo và chia sẻ qua git. Tìm kiếm của Trailnote chỉ khớp theo từ, không theo nghĩa. Trailnote là một file exe Rust, không cần cài Python.

## Tải bản dựng sẵn

Trên Windows, tải `trailnote-0.1.3-windows-x64.zip` ở [bản phát hành mới nhất](https://github.com/iNguyenQuocDoan/Trailnote/releases/latest). Trong đó có `trailnote.exe` (dòng lệnh và MCP server) và `trailnote-app.exe` (ứng dụng desktop). Đặt `trailnote.exe` vào một thư mục nằm trong `PATH`.

## Ứng dụng desktop

```sh
cargo build --release -p trailnote-app
```

File chạy nằm ở `target/release/trailnote-app.exe` (Windows) hoặc `target/release/trailnote-app` (macOS, Linux). Đây là một file duy nhất, có thể chép đi đâu cũng được.

Yêu cầu khi build:

- Windows: WebView2, có sẵn trên Windows 10/11.
- macOS: Xcode Command Line Tools.
- Linux: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `librsvg2-dev` (tên gói trên Debian/Ubuntu).

App có tiếng Anh và tiếng Việt, mở bằng ngôn ngữ của máy, đổi được ở cuối cột trái. Trong app:

- **Thêm dự án…** chọn thư mục dự án. Trailnote tạo `.memory/` và thêm mục hướng dẫn vào `AGENTS.md`.
- **Nhập file** / **Nhập thư mục** chọn file `.md`, có thể gán phân loại và tag. Sau khi nhập, app báo rõ file nào đã nhập, file nào bị bỏ qua vì trùng nội dung hay trùng tên. File trùng tên có thể nhập lại dưới tên mới bằng một nút bấm.
- Bấm vào ghi chú để xem và sửa. `Ctrl+S` để lưu. Nếu file đã bị sửa ở nơi khác (bởi agent, editor khác) kể từ lúc mở, app không lưu đè mà cho mở bản trên ổ đĩa.
- Cột trái lọc theo phân loại và tag. Ô tìm kiếm tìm ghi chú chứa đủ mọi từ, gõ không dấu cũng được.
- **Tìm trùng lặp** liệt kê các ghi chú có nội dung giống nhau.
- **Kiểm tra ghi chú** báo link hỏng, số mục bị trùng và các lỗi khác mà `trailnote check` tìm được.
- **Mẫu cho dự án mới**: thêm dự án chưa có `.memory/` thì app hỏi dự án để viết code, viết khoá luận hay cả hai, rồi chép ghi chú của mẫu tương ứng. Mẫu cho khoá luận có `THESIS`, `SOURCES`, `WRITING`, `FEEDBACK`, `STATUS`. Mẫu cho code lần đầu có sẵn 9 file: `ARCHITECTURE` và `DECISIONS` (SA), `REQUIREMENTS` (BA), `TESTING` và `EDGE_CASES` (QA), `CONVENTIONS` (quy ước riêng của dự án), `KNOWN_ISSUES` (lỗi đã gặp), `STATUS` (tiến độ), `RULES` (quy tắc làm việc của bạn, không chép vào dự án). Sửa, thêm, xoá tuỳ ý.
- **Kết nối Claude Code** thêm dòng `@AGENTS.md` và `@.memory/INDEX.md` vào `CLAUDE.md` của dự án đang mở. Nút **Kết nối RULES.md với Claude Code** trong phần mẫu thêm `RULES.md` vào `CLAUDE.md` của riêng bạn, dùng cho mọi dự án.
- App theo dõi `.memory/` của dự án đang mở. Khi agent hoặc editor khác thêm, sửa, xoá file, danh sách và `INDEX.md` tự cập nhật.

Muốn tạo bộ cài (`.msi`, `.dmg`, `.deb`...) thì cài Tauri CLI rồi build:

```sh
cargo install tauri-cli --version "^2"
cd crates/trailnote-app
cargo tauri build
```

## Dòng lệnh

Cần Rust 1.89 trở lên.

```sh
cargo install --path crates/trailnote-cli
```

Lệnh `trailnote` được cài vào `~/.cargo/bin`.

## Bắt đầu nhanh

```sh
cd my-project
trailnote init                                  # hỏi làm code, khoá luận hay cả hai, rồi tạo .memory/
trailnote connect claude                        # chỉ cho Claude Code: nạp mục lục vào mọi phiên
trailnote import ~/notes/auth.md                # nhập một file
trailnote import ~/notes/backend --category api # nhập cả thư mục, gán category
trailnote list
trailnote search token hết hạn
```

## Kết nối agent qua MCP

`trailnote mcp` chạy một MCP server qua stdio. Agent có 5 công cụ: `list_notes`, `search_notes`, `read_note`, `create_note`, `edit_note`. `read_note` đọc được riêng một mục theo heading thay vì cả ghi chú dài, ghi chú dài hơn 20.000 ký tự thì đọc từng phần. `search_notes` trả về nhiều nhất mười ghi chú, dòng quá dài thì chỉ hiện đoạn khớp. `edit_note` chỉ thay một đoạn và giữ nguyên phần còn lại; đoạn đó đã bị nơi khác sửa thì không ghi gì. Không có công cụ xoá. Ghi chú có vẻ chứa thông tin đăng nhập (API key, token GitHub, AWS hay npm, private key, mật khẩu nằm trong URL hoặc gán cho biến như `DB_PASSWORD`) bị từ chối, để nó không lọt vào file được commit.

Cần cài lệnh `trailnote` vào PATH trước (`cargo install --path crates/trailnote-cli`).

Plugin cho Claude Code nối MCP server ở mọi dự án. Nó kèm một skill dặn Claude khi nào đọc ghi chú và điều gì đáng lưu:

```
/plugin marketplace add iNguyenQuocDoan/Trailnote
/plugin install trailnote@inguyenquocdoan
```

Sau đó chạy `trailnote connect claude` một lần trong mỗi dự án, để phiên nào cũng bắt đầu với mục lục ghi chú. Plugin không tự làm việc này.

Với Claude Desktop trên Windows, tải `trailnote-0.1.3-windows-x64.mcpb` ở [bản phát hành mới nhất](https://github.com/iNguyenQuocDoan/Trailnote/releases/latest) rồi mở bằng Claude Desktop. Nó hỏi thư mục dự án có ghi chú cần dùng. Gói này có sẵn `trailnote.exe`, không cần cài thêm gì.

Nếu chỉ cần MCP, chạy trong thư mục dự án:

```sh
claude mcp add trailnote -- trailnote mcp
```

Hoặc dùng chung cho cả nhóm bằng file `.mcp.json` ở gốc dự án (Cursor dùng cùng dạng này trong `.cursor/mcp.json`):

```json
{
  "mcpServers": {
    "trailnote": { "command": "trailnote", "args": ["mcp"] }
  }
}
```

Codex, trong `~/.codex/config.toml`:

```toml
[mcp_servers.trailnote]
command = "trailnote"
args = ["mcp"]
```

Server tìm dự án từ thư mục mà agent khởi động nó. Nếu agent khởi động ở chỗ khác, chỉ rõ bằng `trailnote mcp --root /đường/dẫn/dự-án`.

## Sau khi `init`, project có gì

```
my-project/
  AGENTS.md          mục "Project memory" nằm giữa <!-- trailnote:start --> và <!-- trailnote:end -->
  .memory/
    INDEX.md         danh sách mọi ghi chú, nhóm theo category (trailnote tự tạo lại)
    auth.md
    backend/db.md
```

`AGENTS.md` hướng dẫn agent đọc `INDEX.md` trước, rồi chỉ mở những ghi chú liên quan đến việc đang làm, không nạp cả thư mục. Trong phạm vi việc đã duyệt, agent tự cập nhật mọi ghi chú. Agent chỉ hỏi khi thay đổi yêu cầu, nghiệp vụ, kiến trúc, quyết định hay quy tắc mà bạn chưa duyệt, hoặc khi xoá kiến thức không còn lưu ở đâu khác. Phần nằm ngoài hai dấu đánh dấu là của bạn, Trailnote không động vào. Nếu `AGENTS.md` chưa có thì Trailnote tạo mới.

## Các lệnh

| Lệnh | Việc làm |
|------|----------|
| `trailnote init [PATH] [--name N] [--for code\|thesis\|both]` | Tạo `.memory/`, ghi `INDEX.md`, thêm mục vào `AGENTS.md`, đăng ký workspace, chép ghi chú mẫu vào dự án mới. Không có `--for` thì hỏi dự án dùng để làm gì; chạy trong script thì lấy `code`. Dự án đã có ghi chú thì `--for` chỉ thêm ghi chú còn thiếu. Chạy lại không sao. |
| `trailnote workspace list` | Liệt kê các workspace đã đăng ký. `(missing)` nghĩa là thư mục không còn. |
| `trailnote workspace remove N` | Bỏ đăng ký. File trong project giữ nguyên. |
| `trailnote import PATH... [--category C] [--tag T]... [--keep-both]` | Nhập file `.md` hoặc mọi file `.md` trong thư mục. |
| `trailnote list [--category C] [--tag T]` | Liệt kê ghi chú. |
| `trailnote show NOTE` | In nội dung ghi chú. |
| `trailnote edit NOTE` | Mở ghi chú bằng `$VISUAL` hoặc `$EDITOR`. Nếu không đặt thì dùng `notepad` trên Windows, `vi` trên hệ khác. |
| `trailnote search WORD... [--category C]` | Tìm ghi chú chứa đủ mọi từ (không phân biệt hoa thường, gõ không dấu cũng được), ghi chú khớp nhất lên trước. Không ghi chú nào có đủ từ ở cùng một chỗ thì in các ghi chú gần nhất, từ còn thiếu, và báo khi các từ chỉ nằm rải rác. |
| `trailnote tag NOTE [--category C \| --clear-category] [--add T]... [--remove T]... [--status S] [--verified NGÀY]` | Đổi category, tag, trạng thái và ngày kiểm tra gần nhất. `--status active` và `--verified=` bỏ hai mục này. |
| `trailnote dupes` | Liệt kê các ghi chú trong `.memory/` có nội dung giống nhau. |
| `trailnote check` | Báo lỗi trong ghi chú theo dạng `note.md:dòng`: link hỏng, số mục như `ADR-001` dùng hai lần, `Superseded by` trỏ tới mục không có, pull request còn ghi "chưa merge" trong khi ghi chú khác ghi là đã merge, `status` hoặc `last_verified` sai, mục lục cũ. Không sửa gì. Có lỗi thì mã thoát khác 0, nên chạy được trong CI. |
| `trailnote sync [--all]` | Tạo lại `INDEX.md` và mục trong `AGENTS.md`. Chạy sau khi sửa file bằng tay, hoặc khi git báo xung đột ở `INDEX.md`. `--all` làm cho mọi dự án đã đăng ký, ví dụ sau khi cập nhật Trailnote. |
| `trailnote connect claude [--global]` | Thêm `@AGENTS.md` và `@.memory/INDEX.md` vào `CLAUDE.md` của dự án. Có `--global` thì thêm `RULES.md` của mẫu vào `CLAUDE.md` của riêng bạn. Chạy lại không sao. |
| `trailnote mcp [--root PATH]` | Chạy MCP server qua stdio cho agent. |

`NOTE` là đường dẫn bên trong `.memory/`, có hoặc không có đuôi `.md`: `auth`, `backend/db.md`, `.memory/backend/db.md` đều được.

Mặc định trailnote tìm workspace từ thư mục hiện tại đi lên. Có thể dùng `-w NAME` để chọn workspace đã đăng ký từ bất kỳ đâu, hoặc `-w @template` và `-w @thesis` để sửa mẫu cho code và mẫu cho khoá luận:

```sh
trailnote -w my-project search postgres
```

## Nhập file và chống ghi đè

`import` không bao giờ ghi đè một ghi chú đã có:

- **duplicate**: nội dung đã có trong bộ nhớ (so phần thân, bỏ qua frontmatter và khác biệt CRLF/LF). File bị bỏ qua.
- **conflict**: trùng tên với ghi chú đã có nhưng nội dung khác. File bị bỏ qua, ghi chú cũ giữ nguyên. Thêm `--keep-both` để nhập file đó dưới tên mới (`note-2.md`, `note-3.md`...).

Khi nhập thư mục, cấu trúc thư mục con được giữ nguyên. Các thư mục ẩn (`.git`, `.memory`...), `node_modules` và `target` bị bỏ qua. Nếu có một nguồn không hợp lệ (không phải `.md`, không đọc được dạng UTF-8) thì cả lần nhập dừng trước khi ghi bất kỳ file nào.

Không có `--category` hay `--tag` thì file được chép nguyên từng byte.

## Phân loại

Category và tag nằm trong frontmatter YAML của chính file:

```markdown
---
category: decisions
tags: [db, postgres]
---
# Chọn Postgres
...
```

trailnote chỉ đọc và ghi bốn khóa `category`, `tags`, `status` và `last_verified`. Mọi dòng frontmatter khác được giữ nguyên. Tag dạng danh sách nhiều dòng (`tags:` rồi `- a`) cũng đọc được. Khi ghi lại, trailnote đổi sang dạng `[a, b]`.

Category và tag không được chứa `, [ ] { } : # " '` và không được bắt đầu bằng ký tự đặc biệt của YAML. Nhờ vậy frontmatter luôn còn là YAML hợp lệ.

`status` là `draft`, `active`, `outdated` (có thể đã sai), `deprecated` (đã bị thay thế) hoặc `archived` (chỉ để tra cứu). Không ghi thì là `active`. `last_verified` là ngày gần nhất có người đối chiếu ghi chú với thực tế, dạng `2026-12-31`. `INDEX.md` và MCP ghi trạng thái cạnh ghi chú không phải `active`, nên agent biết trước khi mở. trailnote không tự đổi trạng thái.

## Cấu hình

Danh sách workspace là file `workspaces.tsv` nằm trong:

- Windows: `%APPDATA%\trailnote\`
- macOS: `~/Library/Application Support/trailnote/`
- Linux: `$XDG_CONFIG_HOME/trailnote/` hoặc `~/.config/trailnote/`

Mẫu cho code nằm trong thư mục con `template/.memory/` ở cùng chỗ, mẫu cho khoá luận ở `template-thesis/.memory/`. Đặt biến `TRAILNOTE_HOME` để dùng thư mục khác.

Muốn dùng VS Code để sửa trên Windows: `$env:EDITOR = "code.cmd --wait"`.

## Cấu trúc mã nguồn

```
crates/
  trailnote-core/   thư viện: Workspace, import, search, phân loại, registry, AGENTS.md
    src/workspace.rs    thao tác trên .memory/
    src/frontmatter.rs  đọc/ghi category, tags, status, last_verified
    src/agents.rs       mục trailnote trong AGENTS.md
    src/registry.rs     danh sách workspace, mẫu cho dự án mới
    src/claude.rs       thêm import vào CLAUDE.md
    src/secrets.rs      nhận ra token, key, mật khẩu trước khi lưu
  trailnote-cli/    binary `trailnote`, chỉ phân tích tham số rồi gọi trailnote-core
    src/mcp.rs   MCP server (JSON-RPC qua stdio, không dùng SDK)
  trailnote-app/    ứng dụng Tauri 2
    src/main.rs  các lệnh Tauri, mỗi lệnh gọi thẳng một hàm của trailnote-core
    ui/          HTML, CSS, JS thuần, không cần Node hay bundler
plugins/trailnote/  plugin Claude Code: MCP server và skill project-memory
mcpb/            manifest của extension cho Claude Desktop; server.json để đăng lên MCP Registry
```

Toàn bộ logic nằm ở `trailnote-core`. CLI, MCP server và app chỉ là lớp mỏng gọi cùng các hàm `Workspace::docs`, `read`, `create`, `save`, `import`, `search`, `classify`, `duplicates`, `sync`. Vì mỗi lần gọi đều đọc thẳng từ thư mục, không có cache nào bị lệch khi người dùng hoặc agent sửa file bên ngoài.

## Chạy test

```sh
cargo test
```

## Giới hạn hiện tại

- Mỗi lệnh đọc lại toàn bộ `.memory/`. Với vài nghìn ghi chú vẫn nhanh. Nếu lớn hơn nhiều thì cần thêm index.
- Tìm kiếm khớp theo từ, không theo nghĩa. Từ có tối đa ba chữ cái chỉ khớp ở đầu một từ: `ram` không ra `params`.
- `trailnote check` không biết ghi chú còn đúng hay không. Với pull request, nó chỉ so các ghi chú với nhau, và chỉ hiểu các cách viết "chưa merge", "merge ngày 2026-12-29", hoặc danh sách dưới tiêu đề `Đã merge`, bằng tiếng Anh và tiếng Việt.
- Trailnote không thấy được thay đổi mà chương trình khác ghi đúng vào khoảnh khắc giữa lúc đọc và lúc thay file.
- Tiêu đề lấy từ dòng `# ` đầu tiên của thân file, nếu không có thì lấy tên file.

## Giấy phép

MIT hoặc Apache-2.0, tuỳ bạn chọn. Xem [LICENSE-MIT](LICENSE-MIT) và [LICENSE-APACHE](LICENSE-APACHE).
