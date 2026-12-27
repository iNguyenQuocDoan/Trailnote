---
category: testing
---
# Testing

<!-- Written by QA and developers. Read before writing or changing tests. -->

## Commands
- All tests:
- A single test:
- Lint, type check, format:

## Layout
- Unit tests:
- Integration and E2E tests:
- Fixtures, sample data:

## What To Test
- Every change with logic: happy path, unhappy path, edge cases.
- Every fixed bug: one regression test. Write the test's name in KNOWN_ISSUES.md.
- The acceptance criteria in REQUIREMENTS.md are the source for business tests.

## Rules
- Tests check behavior, not implementation details.
- When a test fails, find the cause. Do not change a test to make it pass, and do not skip or delete a failing one.
- Tests do not depend on run order, the system clock or an outside network.

## Test Cases
<!-- Manual tests or E2E scenarios, one entry each:

### TC-001: Name
- Related to: US-xxx, ISSUE-xxx
- Preconditions:
- Steps:
- Expected result:
-->

## Known Gaps
- Not covered by tests yet:
- Slow or flaky tests:
