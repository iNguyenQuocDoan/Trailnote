---
category: conventions
---
# General Rules

<!-- General rules and working preferences, for every project. The original is the file in the Trailnote template (`trailnote -w @template edit RULES.md`): edit it only there. Read before writing code. Rules of a single project go in CONVENTIONS.md, not here. Where the two files differ, follow CONVENTIONS.md. -->

## Working With Me
- Ask me before:
- How to commit and open pull requests:
- What to check before saying a task is done:

## Code Style
- Follow the language's standard style guide and formatter.
- Name things after the business domain, consistent with the code around them.
- Change only what the task covers. Do not refactor, rename or reformat anything else.

## Keep It Simple
- Choose the smallest solution that meets the requirement. If nobody needs it yet, do not build it.
- Use what is already there first: code in the project, the standard library, installed dependencies. Do not add a dependency to save a few lines.
- Do not add abstractions, interfaces, options, config or wrappers for later use.
- Do not handle cases that cannot happen.
- Delete unused code. Do not keep it just in case.

## No AI Slop
- Comments explain only the reasons the code cannot show. No comments that retell the code.
- Leave no dead code, debug logging or TODO without an owner.
- User interface: no gradients, no pill-shaped labels, no letter-spaced capitals as labels, no repeated tags, no hint line under every field.
- Text (interface, documents, commits): short, direct sentences. No pleasantries, no closing summary that repeats what was said, no clichés, no long dashes to join ideas.
- Do not make things up. Never present an API, a number, a function name or a test result as fact without checking it.

## Error Handling
- Handle an error where the code knows what to do about it. Everywhere else, return it with context.
- Do not swallow errors. Do not hide a business error behind a default value.
- Validate data at the edges of the system: user input, external APIs, files.

## Security
- Never write a secret into code, logs or notes.
- Check permissions on the server, not only in the interface.

## Documentation
- Within the work that was approved, keep every note true without asking, whichever file it is in: progress, bugs and their causes, verified knowledge, corrections, and documentation that has to match what was built or decided.
- Get approval first only when the change itself is new: a requirement, business rule, architecture, decision or working rule I have not approved. What I asked for or agreed to is approved. A wish, a doubt or an idea still being weighed is not. Put all open questions into one message.
- Also get approval before deleting knowledge that is not kept anywhere else.
- Write only what has been verified.

## Definition of Done
- The build and the related tests pass (see TESTING.md).
- New logic has tests. Fixed bugs have a regression test.
- Nothing outside the scope was changed.
- Related documents are updated. A change that still needs approval is proposed.
