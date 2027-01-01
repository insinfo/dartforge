// What `_internal/vm/lib/regexp_patch.dart` of the SDK 3.14 asks beyond
// `core/regexp_patch.dart` (overlay `native_sdk/`): its `_RegExpMatch` reads the
// positions by `_start` and `_end` and looks a name up in `_groupNameList`,
// because two groups may have one name; the pattern has the syntax of ES2025, and
// the `FormatException` carries it as its source.

part of "core_patch.dart";

class _RegExpMatch implements RegExpMatch {
  int _start(int groupIdx) =>
      groupIdx == 0 ? start : _groups![2 * groupIdx - 2];

  int _end(int groupIdx) => groupIdx == 0 ? end : _groups![2 * groupIdx - 1];
}

class _RegExp implements RegExp {
  factory _RegExp(
    String pattern, {
    bool multiLine = false,
    bool caseSensitive = true,
    bool unicode = false,
    bool dotAll = false,
  }) {
    final program = _compile(
      pattern,
      multiLine,
      caseSensitive,
      unicode,
      dotAll,
    );
    if (program == null) throw FormatException(_errorNative(), pattern);
    return _RegExp._(
      pattern,
      multiLine,
      caseSensitive,
      unicode,
      dotAll,
      program,
      _groups(program),
    );
  }

  @pragma("vm:external-name", "DartForge_regexp_compile_es2025")
  external static Object? _compile(
    String patternText,
    bool multiLine,
    bool caseSensitive,
    bool unicode,
    bool dotAll,
  );

  List? get _groupNameList {
    final n = _nameCount(_program);
    if (n == 0) return null;
    return <Object>[
      for (var i = 0; i < n; i++) ...[
        _nameNative(_program, i),
        _nameIndex(_program, i),
      ],
    ];
  }
}
