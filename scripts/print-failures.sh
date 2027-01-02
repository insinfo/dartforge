#!/bin/sh
# What each red program of a report of dartforge-differential printed, beside what the
# VM printed, its exit codes and the first line of its stderr, which says when the time
# ran out: the machine of a cloud proof is gone when somebody asks. At most 300 lines.
# usage: scripts/print-failures.sh REPORT
set -eu
awk '
  /^[^ ]/ { red = /^(FAIL|PROD!|DEV!|DARTFAIL|DART!|JIT≠AOT)/ }
  red && ++lines <= 300
  END { if (lines > 300) print "… (" lines - 300 " more lines in the report)" }
' "$1" | cut -c1-640
