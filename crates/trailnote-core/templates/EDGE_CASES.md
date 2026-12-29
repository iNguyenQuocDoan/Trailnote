---
category: testing
---
# Edge Cases

<!-- Written by QA and developers. Read before designing, coding or testing a feature. Delete the groups this project does not have. Bugs that already happened go in KNOWN_ISSUES.md, business rules in REQUIREMENTS.md. -->

## How To Use
- For each feature, go through the checklist and pick the cases that can really happen. Skip the ones that cannot.
- Write each picked case under Project Cases with its expected result. If nobody knows the right result, add it to Open Questions in REQUIREMENTS.md.
- Start with cases that lose data, get money wrong or expose data. Display problems come last.

## Checklist

### Input
- Missing field, `null`, empty string, only whitespace.
- Exactly at the limit, one below, one above.
- Accented text in Unicode NFC and NFD: it looks the same but does not compare equal.
- Emoji, invisible characters, line breaks, very long text without spaces.
- HTML, quotes, `../` in a file name.
- Text pasted from Word or Excel: curly quotes, non-breaking spaces, tabs.

### Numbers and Money
- 0, negative, very large, `NaN`.
- Floating point error: `0.1 + 0.2`. Rounded parts that do not add up to the total.
- `1.000` and `1,000` mean different numbers in different locales.
- Division by zero, a percentage of zero.

### Time
- Client and server in different time zones. Events at 23:59 and 00:00.
- Daylight saving time: an hour that is skipped or happens twice.
- February 29, end of month, end of year, one month after the 31st.
- The user's clock is wrong.
- An action at the exact moment something expires.

### Lists
- 0 items, 1 item, very many items.
- Duplicate items, equal sort values.
- Items added or removed while the user moves between pages.
- Deleting the last item on the last page.

### Repeated and Concurrent Actions
- Submit clicked twice. A request sent again after the first one succeeded.
- Two people edit the same record. Two people take the last item.
- One person with two tabs or two devices.
- An old response arrives after a newer one and overwrites it.
- A webhook or message arrives twice, or out of order.

### Network and Outside Services
- Connection lost halfway, slow network, a timeout after the server finished the work.
- An outside API returns 429, 500, an empty body, or HTML instead of JSON.
- A realtime connection drops and comes back: missed or repeated events.

### State
- Step 2 fails after step 1 was saved: is the data left half done?
- Back button, page reload, a direct link into the middle of a flow.
- An action on something that was just deleted or changed state.
- The process is killed while writing.
- Old data without a field that a new version added.

### Permissions and Sessions
- Changing an ID in the URL to see someone else's data.
- Calling the API behind a button the interface hides.
- The session expires while a form is being filled in: is the input lost?
- A role is lowered or an account is locked while its user is signed in.

### Files
- 0 bytes, too large, an extension that does not match the content.
- Names with accents or spaces, duplicate names, names that differ only in case.
- Paths over 260 characters on Windows. A file another program has open.
- CRLF and LF, with and without a BOM.
- Disk full, no write permission.

### Interface
- Loading, empty and error states.
- 320px wide screen, 200% zoom, an on-screen keyboard covering the input.
- Very long names, very long numbers, broken images.
- Keyboard only. Enter pressed while an input method (Japanese, Chinese, Vietnamese) is still composing.

### AI and LLM
- The model returns invalid JSON, output cut off by the token limit, nothing, or a refusal.
- A document or web page contains instructions aimed at the model.
- The conversation is longer than the context window.
- The model calls a tool that does not exist, passes wrong arguments, or repeats one tool forever.

## Project Cases
<!-- One entry per case:

### EC-001: Name of the case
- Related to: US-xxx, BR-xxx
- Situation:
- Expected result:
- Impact: Data loss / Wrong business result / Display
- Test: name of the test, or "none yet"
-->
