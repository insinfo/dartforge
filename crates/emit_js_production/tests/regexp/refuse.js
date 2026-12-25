// The `RegExp` of a browser without lookbehind.
"use strict";
{
  const Native = RegExp;
  globalThis.RegExp = new Proxy(Native, {
    construct(_, [pattern, flags]) {
      if (/\(\?<[=!]/.test(pattern)) throw new SyntaxError("Invalid regular expression: invalid group specifier name");
      return new Native(pattern, flags);
    }
  });
}
