"""patch_gen.py: the changes to the copy of DartFuzz 1.101 (SDK 3.14.5), once, on the original files of --from DIR.
- no package:args, no main (gen.dart has it);
- // @dart=3.6 instead of 2.14, X0 is a `mixin class` (the only class that others mix in);
- no dart:io, dart:isolate or dart:cli, nor what the generator calls from them: one program for the VM, JavaScript and executables;
- running out of memory or stack prints @@OOM and ends the program with a function, not with exit()."""
import re, shutil, sys, os
F = sys.argv[1]; H = os.path.dirname(os.path.abspath(__file__)) + '/gen'; os.makedirs(H, exist_ok=True)
for f in ('dartfuzz_ffi_api.dart', 'dartfuzz_type_table.dart'): shutil.copy(f'{F}/{f}', H)
t = open(f'{F}/dartfuzz.dart').read()
def one(a, b, n=1):
    global t
    assert t.count(a) == n, (t.count(a), a); t = t.replace(a, b)
one("import 'package:args/args.dart';\n", '')
t = t[:t.index("// Generate seed. By default")]
one("emitLn('// @dart=2.14');", "emitLn('// @dart=3.6');")
for l in ('cli', 'io', 'isolate'): one(f"    emitImport('dart:{l}');\n", '')
one("emit('class X0 ');", "emit('mixin class X0 ');")
one("emitLn('exit($oomExitCode);', newline: false)", "emitLn('oom();', newline: false)", 4)
one("    // Generate.\n    emitHeader();\n", "    // Generate.\n    emitHeader();\n    emitLn(\"Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }\");\n")
# --web: only integers that JavaScript has; and one failure must not hide the global variables after it.
one("    this.emask,\n  });", "    this.emask,\n    this.web = false,\n  });\n  final bool web;")
one("emit('${oneOf(interestingIntegers)}');", "emit('${oneOf(web ? webIntegers : interestingIntegers)}');")
one("  static const List<int> interestingIntegers = [", "  static final webIntegers = [for (final i in interestingIntegers) if (i.abs() <= 1 << 53 && i != -1 << 63) i, 1 << 53, -(1 << 53), (1 << 53) - 1];\n  static const List<int> interestingIntegers = [")
one("""    emitTryCatchFinally(() {
      for (var i = 0; i < globalVars.length; i++) {
        emitPrint('$varName$i: \\$$varName$i');
        emitNewline();
      }
    }, () => emitPrint('print() throws'));""", """    for (var i = 0; i < globalVars.length; i++) {
      emitTryCatchFinally(() => emitPrint('$varName$i: \\$$varName$i'), () => emitPrint('$varName$i throws'));
      emitNewline();
    }""")
open(f'{H}/dartfuzz.dart', 'w').write(t)
t = open(f'{F}/dartfuzz_api_table.dart').read()
t, n = re.subn(r"    DartLib\(\s*'(?:NetworkInterface|SecurityContext|RawSocketOption|ZLibOption|OSError|Isolate)\.[A-Za-z0-9]*',\s*\[[^\]]*\],\s*(?:true|false),?\s*\),\n", '', t)
assert not re.search(r"(NetworkInterface|SecurityContext|RawSocketOption|ZLibOption|OSError|Isolate)\.", t)
open(f'{H}/dartfuzz_api_table.dart', 'w').write(t); print(n, 'library members out')
