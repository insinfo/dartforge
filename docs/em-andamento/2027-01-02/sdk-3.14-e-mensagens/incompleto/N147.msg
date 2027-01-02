Native: every loop serves the requests of its isolate, in chunks (N147)

A `for` with a counter and a fixed bound had no safepoint, so that LLVM could vectorize it. A
loop of billions of iterations did not see an immediate `kill`, a `ping` or a pause before its
end. So did a nest of short loops, a chain of calls that doubles at each level, and a
`continue` to a case of a `switch`.

- Such a loop now runs in chunks with a safepoint at the start of each one: 65,536 iterations,
  or 1,024 where they call something. The iterations inside have none and are still the loop
  that LLVM unrolls and vectorizes.
- A nest without calls that starts with at most 5,120 iterations in all runs in a copy without
  safepoints, and so does one between near literals.
- A function that has no check of the stack, and with it no safepoint at its entry, runs at most
  65,536 iterations and calls. One that would run more is marked to have the check.
- `continue` to a case above goes through a safepoint.
- The safepoint allocates nothing and runs no Dart, which its table of effects now says. Its
  call is in a function of its own that keeps the registers.
- With the checks of the passes on, the compiler refuses its own code where a cycle has neither
  a safepoint nor a fixed number of iterations.

Closes #94
Closes #380
