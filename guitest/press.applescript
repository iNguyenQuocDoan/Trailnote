on run argv
  set thePid to (item 1 of argv) as integer
  set theName to item 2 of argv
  set tries to ((item 3 of argv) as real) * 5
  set seen to ""
  repeat tries times
    tell application "System Events"
      set p to first process whose unix id is thePid
      set boxes to {}
      repeat with w in windows of p
        set end of boxes to contents of w
        repeat with s in sheets of w
          set end of boxes to contents of s
        end repeat
      end repeat
      repeat with b in boxes
        set names to {}
        try
          set names to name of buttons of b
        end try
        set texts to {}
        try
          set texts to value of static texts of b
        end try
        if (count of texts) > 0 then
          set AppleScript's text item delimiters to " | "
          set seen to (texts as text) & " | " & (names as text)
          if names contains theName then
            delay 0.3
            click button theName of b
            return "pressed " & seen
          end if
        end if
      end repeat
    end tell
    delay 0.2
  end repeat
  if seen is "" then return "none"
  return "nobutton " & seen
end run
