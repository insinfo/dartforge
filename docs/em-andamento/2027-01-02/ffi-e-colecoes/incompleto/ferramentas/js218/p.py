"""p.py: js218.diff, over the main of now: the production runtime leaves `Error.stackTraceLimit` alone."""
import os, subprocess, tempfile
W = os.path.dirname(os.path.abspath(__file__)); R = W + '/../../..'; env = dict(os.environ, GIT_INDEX_FILE=tempfile.mkdtemp() + '/i')
g = lambda *a, **k: subprocess.run(['git', *a], cwd=R, env=env, capture_output=True, text=True, check=True, **k).stdout
def put(p, t): h = g('hash-object', '-w', '--stdin', input=t).strip(); g('update-index', '--add', '--cacheinfo', f'100644,{h},{p}')
g('read-tree', 'HEAD')
for d, has in (('js221', 'asynchronous_errors_are'), ('js222', 'traceText')):  # What goes in first, when it is not in main yet.
    if not (has in g('ls-files') or subprocess.run(['git', 'grep', '--cached', '-q', has], cwd=R, env=env).returncode == 0): g('apply', '--cached', f'{W}/../{d}.diff')
base = g('write-tree').strip(); p = 'crates/emit_js/src/sdk_patches.rs'; s = g('show', ':' + p)
a = '''        "    var globalState = self; // Production: the file defines it first.\\n",
    ),
'''; assert s.count(a) == 1
s = s.replace(a, a + '''    // DDC asks V8 for whole stack traces. dart2js leaves the limit of the page
    // (10 frames in V8): each error captures its stack when it is made, in a
    // time that grows with the frames.
    (
        Some("DARTFORGE_JSPROD_STACK_LIMIT"),
        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
        r#"    // By default, stack traces cutoff at 10.  Set the limit to Infinity for
    // better debugging.
    if (globalState.Error) {
      globalState.Error.stackTraceLimit = Infinity;
    }
"#,
        r#"    // Production: the stack trace limit is the one of the page.
"#,
    ),
''')
put(p, s); put('crates/emit_js_production/tests/stack_traces.rs', open(W + '/stack_traces.rs').read())
put('crates/emit_js_production/tests/stack_traces.dart', '// The frames of each kind of stack trace (`stack_traces.rs`).\n' + open(W + '/lab/stack.dart').read())
open(W + '/../js218.diff', 'w').write(g('diff', '--cached', base)); print(g('diff', '--cached', '--stat', base))
