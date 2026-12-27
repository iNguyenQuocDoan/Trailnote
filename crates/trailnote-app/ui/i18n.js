// Every text the window shows, once per language. A new language needs an entry
// here and an <option> in index.html.
const plural = (n, one, many) => `${n} ${n === 1 ? one : many}`;

const MESSAGES = {
  en: {
    language: 'Language',
    projects: 'Projects',
    addProject: 'Add project…',
    template: 'Template for new projects',
    categories: 'Categories',
    tags: 'Tags',
    sync: 'Update INDEX.md and AGENTS.md',
    connectClaude: 'Connect Claude Code',
    forgetProject: 'Remove project from list',
    searchNotes: 'Search notes',
    newNote: 'New note',
    importFiles: 'Import files',
    importFolder: 'Import folder',
    findDuplicates: 'Find duplicates',

    leaveQuestion: 'This note has unsaved changes. Discard them?',
    discard: 'Discard changes',
    stay: 'Stay here',

    folderGone: (path) => `The folder ${path} no longer exists`,
    folderMissing: 'folder missing',
    noProjectTitle: 'Add a project to get started',
    noProjectText: 'Choose the project’s folder. Trailnote creates a .memory/ folder in it for the notes, and adds a section to AGENTS.md that tells agents how to read them.',
    chooseProject: 'Choose project folder…',
    chooseProjectTitle: 'Choose a project folder',
    projectAdded: (name, copied) => copied
      ? `Added ${name}, with ${plural(copied, 'note', 'notes')} from the template.`
      : `Added ${name}.`,
    forgetQuestion: (name) => `Remove ${name} from the list? Its .memory/ folder and notes stay on disk.`,
    forget: 'Remove from list',
    cancel: 'Cancel',

    changedElsewhere: (id) => `${id} was just changed elsewhere. Showing the new version.`,
    goneElsewhere: (id) => `${id} was deleted or renamed elsewhere.`,

    all: 'All',
    uncategorized: 'Uncategorized',
    noMatch: (query) => `No note contains “${query}”.`,
    noneHere: 'No notes here.',
    noNotes: 'No notes yet. Import .md files or create a note.',

    category: 'Category',
    commaSeparated: 'separated by commas',
    noteText: 'Note text',
    save: 'Save',
    unsaved: 'Unsaved changes',
    saved: 'Saved.',
    fileChanged: 'The file was changed elsewhere. ',
    openDiskVersion: 'Open the version on disk (discards changes here)',
    saveFailed: 'Not saved. See the error in the bar below.',
    applyMeta: 'Update category and tags',
    saveFirst: 'Save the note before changing its category or tags.',
    metaApplied: 'Category and tags updated.',

    templateText: 'When you add a project that has no .memory/ folder yet, the notes here are copied into it, except RULES.md. Projects that already have .memory/ are not affected. Edit, add and delete template notes like any other note.',
    rulesText: 'RULES.md holds your own working rules, and this is the only copy. Connect it to Claude Code and every session reads it.',
    connectRules: 'Connect RULES.md to Claude Code',
    emptyTitle: 'This project has no notes yet',
    homeTitle: 'Choose a note to read or edit',
    emptyText: 'Import the .md files you have, or write the first note. Notes are saved as files in the project’s .memory/ folder.',
    homeText: (n) => `${plural(n, 'note', 'notes')} in .memory/. Agents read the list in .memory/INDEX.md, then open the notes they need.`,

    newNoteExample: 'decisions/choose-database',
    newNoteText: 'Name the file inside .memory/. Use / to put it in a subfolder. An existing note is never overwritten.',
    fileName: 'File name',
    createNote: 'Create note',
    noteCreated: (id) => `Created ${id}.`,

    pickFolderTitle: 'Choose a folder of .md files',
    pickFilesTitle: 'Choose .md files',
    importFolderTitle: 'Import folder',
    importFilesTitle: (n) => `Import ${plural(n, 'file', 'files')}`,
    importText: 'Files with the same content as an existing note are skipped. Existing notes are never overwritten.',
    andMore: (n) => `and ${n} more`,
    importCategory: 'Category for these files (optional)',
    importTags: 'Tags (optional)',
    keepBoth: 'If the name is taken by a different note, import under a new name',
    import: 'Import',
    importedTitle: (n) => n ? `Imported ${plural(n, 'note', 'notes')}` : 'No notes were imported',
    imported: (n) => `Imported (${n})`,
    skippedDuplicates: (n) => `Skipped, same content (${n})`,
    sameAs: ' same as ',
    skippedConflicts: (n) => `Skipped, name taken (${n})`,
    conflictText: 'A note with this name exists and its content is different. The existing note was kept.',
    nameTakenBy: ' name taken by ',
    importRenamed: 'Import these files under new names',

    duplicatesTitle: (n) => n ? `${plural(n, 'group', 'groups')} of notes with the same content` : 'No notes have the same content',
    duplicatesText: 'Notes in a group have identical text. Open each one to decide which to keep.',
    group: (n) => `Group ${n}`,

    synced: 'Updated .memory/INDEX.md and AGENTS.md.',
    connected: (file, added) => added ? `Connected. Updated ${file}.` : `Already connected. ${file} was not changed.`,
  },

  vi: {
    language: 'Ngôn ngữ',
    projects: 'Dự án',
    addProject: 'Thêm dự án…',
    template: 'Mẫu cho dự án mới',
    categories: 'Phân loại',
    tags: 'Tag',
    sync: 'Cập nhật INDEX.md và AGENTS.md',
    connectClaude: 'Kết nối Claude Code',
    forgetProject: 'Bỏ dự án khỏi danh sách',
    searchNotes: 'Tìm trong ghi chú',
    newNote: 'Ghi chú mới',
    importFiles: 'Nhập file',
    importFolder: 'Nhập thư mục',
    findDuplicates: 'Tìm trùng lặp',

    leaveQuestion: 'Ghi chú này có thay đổi chưa lưu. Bỏ các thay đổi đó?',
    discard: 'Bỏ thay đổi',
    stay: 'Ở lại',

    folderGone: (path) => `Không còn thư mục ${path}`,
    folderMissing: 'mất thư mục',
    noProjectTitle: 'Thêm một dự án để bắt đầu',
    noProjectText: 'Chọn thư mục của dự án. Trailnote tạo thư mục .memory/ trong đó để giữ ghi chú, và thêm vào AGENTS.md một đoạn chỉ cho agent cách đọc chúng.',
    chooseProject: 'Chọn thư mục dự án…',
    chooseProjectTitle: 'Chọn thư mục dự án',
    projectAdded: (name, copied) => copied
      ? `Đã thêm dự án ${name}, kèm ${copied} ghi chú từ mẫu.`
      : `Đã thêm dự án ${name}.`,
    forgetQuestion: (name) => `Bỏ ${name} khỏi danh sách? Thư mục .memory/ và các ghi chú vẫn giữ nguyên trên ổ đĩa.`,
    forget: 'Bỏ khỏi danh sách',
    cancel: 'Huỷ',

    changedElsewhere: (id) => `${id} vừa được sửa ở nơi khác. Đang hiện bản mới.`,
    goneElsewhere: (id) => `${id} đã bị xoá hoặc đổi tên ở nơi khác.`,

    all: 'Tất cả',
    uncategorized: 'Chưa phân loại',
    noMatch: (query) => `Không có ghi chú nào chứa “${query}”.`,
    noneHere: 'Không có ghi chú nào trong mục này.',
    noNotes: 'Chưa có ghi chú. Nhập file .md hoặc tạo ghi chú mới.',

    category: 'Phân loại',
    commaSeparated: 'cách nhau bằng dấu phẩy',
    noteText: 'Nội dung ghi chú',
    save: 'Lưu',
    unsaved: 'Có thay đổi chưa lưu',
    saved: 'Đã lưu.',
    fileChanged: 'File đã bị sửa ở nơi khác. ',
    openDiskVersion: 'Mở bản trên ổ đĩa (bỏ thay đổi ở đây)',
    saveFailed: 'Chưa lưu được. Xem lỗi ở thanh dưới cùng.',
    applyMeta: 'Đổi phân loại',
    saveFirst: 'Lưu ghi chú trước khi đổi phân loại.',
    metaApplied: 'Đã đổi phân loại.',

    templateText: 'Khi bạn thêm một dự án chưa có thư mục .memory/, các ghi chú ở đây được chép vào đó, trừ RULES.md. Dự án đã có .memory/ không bị ảnh hưởng. Sửa, thêm, xoá ghi chú mẫu như ghi chú thường.',
    rulesText: 'RULES.md giữ quy tắc làm việc của riêng bạn và chỉ có một bản ở đây. Kết nối với Claude Code thì mọi phiên đều đọc file này.',
    connectRules: 'Kết nối RULES.md với Claude Code',
    emptyTitle: 'Dự án này chưa có ghi chú',
    homeTitle: 'Chọn một ghi chú để xem và sửa',
    emptyText: 'Nhập các file .md có sẵn, hoặc viết ghi chú đầu tiên. Ghi chú được lưu thành file trong .memory/ của dự án.',
    homeText: (n) => `${n} ghi chú trong .memory/. Agent đọc danh sách ở .memory/INDEX.md rồi mở ghi chú cần dùng.`,

    newNoteExample: 'quyet-dinh/chon-database',
    newNoteText: 'Đặt tên file trong .memory/. Dùng dấu / để đặt vào thư mục con. Tên đã có sẽ không bị ghi đè.',
    fileName: 'Tên file',
    createNote: 'Tạo ghi chú',
    noteCreated: (id) => `Đã tạo ${id}.`,

    pickFolderTitle: 'Chọn thư mục chứa file .md',
    pickFilesTitle: 'Chọn file .md',
    importFolderTitle: 'Nhập thư mục',
    importFilesTitle: (n) => `Nhập ${n} file`,
    importText: 'File trùng nội dung với ghi chú đã có sẽ được bỏ qua. Ghi chú cũ không bao giờ bị ghi đè.',
    andMore: (n) => `và ${n} mục khác`,
    importCategory: 'Phân loại cho các file này (không bắt buộc)',
    importTags: 'Tag (không bắt buộc)',
    keepBoth: 'Nếu trùng tên với ghi chú khác, vẫn nhập dưới tên mới',
    import: 'Nhập',
    importedTitle: (n) => n ? `Đã nhập ${n} ghi chú` : 'Không có ghi chú nào được nhập',
    imported: (n) => `Đã nhập (${n})`,
    skippedDuplicates: (n) => `Bỏ qua vì trùng nội dung (${n})`,
    sameAs: ' giống ',
    skippedConflicts: (n) => `Bỏ qua vì trùng tên (${n})`,
    conflictText: 'Đã có ghi chú cùng tên nhưng nội dung khác. Ghi chú cũ được giữ nguyên.',
    nameTakenBy: ' trùng tên ',
    importRenamed: 'Nhập các file này dưới tên mới',

    duplicatesTitle: (n) => n ? `${n} nhóm ghi chú trùng nội dung` : 'Không có ghi chú nào trùng nội dung',
    duplicatesText: 'Các ghi chú trong cùng nhóm có phần nội dung giống hệt nhau. Mở từng cái để quyết định giữ cái nào.',
    group: (n) => `Nhóm ${n}`,

    synced: 'Đã cập nhật .memory/INDEX.md và AGENTS.md.',
    connected: (file, added) => added ? `Đã kết nối và cập nhật ${file}.` : `Đã kết nối từ trước, ${file} không đổi.`,
  },
};

// The language picked in the app, otherwise the first one of the computer's that we have.
const lang = [localStorage.getItem('lang'), ...navigator.languages.map((l) => l.split('-')[0])]
  .find((l) => Object.hasOwn(MESSAGES, l)) ?? 'en';
const T = MESSAGES[lang];

document.documentElement.lang = lang;
for (const el of document.querySelectorAll('[data-t]')) el.textContent = T[el.dataset.t];
for (const el of document.querySelectorAll('[data-t-label]')) {
  el.setAttribute('aria-label', T[el.dataset.tLabel]);
  if (el.matches('input')) el.placeholder = T[el.dataset.tLabel];
}
