// Asks Claude the same questions about one set of notes, reached in four ways, and counts tokens and right answers.
// Needs Node 22, git, a signed-in `claude`, and `cargo build -p trailnote-cli`. See docs/benchmark.md.
//   node bench/run.mjs --model sonnet --out bench/results/sonnet.jsonl
import { spawn, execFileSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, writeFileSync, appendFileSync, rmSync, cpSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { parseArgs } from "node:util";

const root = resolve(import.meta.dirname, "..");
const { values: opt } = parseArgs({
  options: {
    model: { type: "string", default: "sonnet" },
    out: { type: "string" },
    repeat: { type: "string", default: "1" },
    jobs: { type: "string", default: "3" },
    questions: { type: "string", default: join(root, "bench/questions.json") },
    // A project folder to use as it is now, instead of this repository at the commit in the questions file.
    project: { type: "string" },
  },
});
if (!opt.out) throw new Error("--out <file.jsonl> is required");

const ABSENT = "NOT IN THE NOTES";
const { commit, questions } = JSON.parse(readFileSync(opt.questions, "utf8"));

const work = mkdtempSync(join(tmpdir(), "trailnote-bench-"));
const project = join(work, "project");
mkdirSync(project);
if (opt.project) {
  for (const name of [".memory", "AGENTS.md"]) cpSync(join(opt.project, name), join(project, name), { recursive: true });
} else {
  const tar = execFileSync("git", ["-C", root, "archive", commit, ".memory", "AGENTS.md"]);
  execFileSync("tar", ["-x"], { cwd: project, input: tar });
}

const notes = readdirSync(join(project, ".memory"), { recursive: true })
  .filter((name) => name.endsWith(".md") && name !== "INDEX.md")
  .sort()
  .map((name) => ({ name: name.replaceAll("\\", "/"), text: readFileSync(join(project, ".memory", name), "utf8") }));

const isRight = (question, answer) =>
  question.expect
    ? !answer.includes(ABSENT) && question.expect.every((pattern) => new RegExp(pattern, "i").test(answer))
    : answer.includes(ABSENT);

// A pattern that its own note does not match would mark every answer wrong.
for (const question of questions.filter((q) => q.expect)) {
  const note = notes.find((n) => n.name === question.note);
  if (!note || !isRight(question, note.text)) throw new Error(`${question.id}: the answer is not in ${question.note}`);
}

const exe = join(root, "target/debug", process.platform === "win32" ? "trailnote.exe" : "trailnote");
writeFileSync(
  join(work, "mcp.json"),
  JSON.stringify({ mcpServers: { trailnote: { command: exe, args: ["mcp"], env: { TRAILNOTE_HOME: join(work, "home") } } } }),
);

const fromNotes = `You answer questions about a software project from its notes. Answer in at most two sentences, in the language of the question. If the notes do not hold the answer, reply only: ${ABSENT}`;
const connected = [
  fromNotes,
  // Claude Code says this in its own prompt. Without it Sonnet made up a folder and gave up.
  `The project folder is ${project}`,
  readFileSync(join(project, "AGENTS.md"), "utf8"),
  readFileSync(join(project, ".memory/INDEX.md"), "utf8"),
].join("\n\n");
const mcpTools = ["list_notes", "search_notes", "read_note"].map((tool) => `mcp__trailnote__${tool}`).join(",");

const ways = {
  // Shows which questions can be guessed without any notes.
  none: { system: "You answer questions about a software project. Answer in at most two sentences, in the language of the question. If you do not know, give your best guess.", args: ["--tools", '""'] },
  all: { system: [fromNotes, ...notes.map((n) => `# File: .memory/${n.name}\n\n${n.text}`)].join("\n\n"), args: ["--tools", '""'] },
  files: { system: connected, args: ["--tools", "Read,Grep,Glob"] },
  trailnote: { system: connected, args: ["--tools", '""', "--mcp-config", `"${join(work, "mcp.json")}"`, "--allowedTools", mcpTools] },
};
for (const [way, { system }] of Object.entries(ways)) writeFileSync(join(work, `${way}.txt`), system);

function ask(way, question) {
  const args = [
    "-p", "--model", opt.model, "--output-format", "stream-json", "--verbose", "--no-session-persistence",
    // Leaves out the settings, hooks, memory and MCP servers of whoever runs this.
    "--setting-sources", '""', "--strict-mcp-config",
    "--system-prompt-file", `"${join(work, `${way}.txt`)}"`, ...ways[way].args,
  ];
  const env = { ...process.env, CLAUDE_CODE_DISABLE_AUTO_MEMORY: "1" };
  delete env.CLAUDECODE;
  return new Promise((done, fail) => {
    const child = spawn("claude", args, { cwd: project, env, shell: true });
    let out = "", err = "";
    child.stdout.setEncoding("utf8").on("data", (text) => (out += text));
    child.stderr.setEncoding("utf8").on("data", (text) => (err += text));
    child.on("error", fail);
    child.on("close", () => {
      const events = out.split("\n").filter((line) => line.startsWith("{")).map((line) => JSON.parse(line));
      const result = events.find((e) => e.type === "result");
      if (!result || result.is_error) return fail(new Error(`${way}/${question.id}: ${result?.result ?? (err || out)}`));
      const turns = events.filter((e) => e.type === "assistant").map((e) => e.message);
      const input = (u) => u.input_tokens + u.cache_creation_input_tokens + u.cache_read_input_tokens;
      done({
        way,
        id: question.id,
        right: isRight(question, result.result),
        context: input(turns.at(-1).usage),
        input: input(result.usage),
        output: result.usage.output_tokens,
        seconds: Math.round(result.duration_ms / 100) / 10,
        model: turns.at(-1).model,
        calls: turns.flatMap((m) => m.content).filter((c) => c.type === "tool_use").map((c) => ({ [c.name.replace("mcp__trailnote__", "")]: c.input })),
        answer: result.result,
      });
    });
    child.stdin.end(question.ask);
  });
}

mkdirSync(dirname(resolve(opt.out)), { recursive: true });
writeFileSync(opt.out, "");
const queue = [];
for (let i = 0; i < Number(opt.repeat); i++) for (const q of questions) for (const way of Object.keys(ways)) queue.push([way, q]);
const rows = [];
await Promise.all(
  Array.from({ length: Number(opt.jobs) }, async () => {
    for (let next; (next = queue.shift()); ) {
      const row = await ask(...next);
      rows.push(row);
      // Tool calls name a temporary folder of whoever runs this.
      const folder = JSON.stringify(project).slice(1, -1);
      const text = [folder, project.replaceAll("\\", "/")].reduce((line, path) => line.replaceAll(path, "."), JSON.stringify(row));
      appendFileSync(opt.out, text + "\n");
    }
  }),
);
rmSync(work, { recursive: true, force: true });

const middle = (list) => list.toSorted((a, b) => a - b)[Math.floor(list.length / 2)];
const absent = new Set(questions.filter((q) => !q.expect).map((q) => q.id));
console.table(
  Object.fromEntries(
    Object.keys(ways).map((way) => {
      const mine = rows.filter((r) => r.way === way);
      const share = (list) => `${list.filter((r) => r.right).length}/${list.length}`;
      return [way, {
        "right": share(mine.filter((r) => !absent.has(r.id))),
        "said it is not there": share(mine.filter((r) => absent.has(r.id))),
        "context, median": middle(mine.map((r) => r.context)),
        "context, max": Math.max(...mine.map((r) => r.context)),
        "input sent, median": middle(mine.map((r) => r.input)),
        "calls, mean": Math.round((mine.reduce((sum, r) => sum + r.calls.length, 0) / mine.length) * 10) / 10,
        "seconds, median": middle(mine.map((r) => r.seconds)),
      }];
    }),
  ),
);
for (const row of rows.filter((r) => !r.right && r.way !== "none")) console.log(`wrong: ${row.way}/${row.id}: ${row.answer}`);
