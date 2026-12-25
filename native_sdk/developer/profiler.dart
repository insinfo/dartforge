// Copyright (c) 2014, the Dart project authors.  Please see the AUTHORS file
// for details. All rights reserved. Use of this source code is governed by a
// BSD-style license that can be found in the LICENSE file.

// DartForge: the VM's `profiler.dart` with the tags (`UserTag`) in Dart,
// without the profiler's natives (`UserTag_*`, `Profiler_getCurrentTag`).
// The statics keep the label table and the current tag local to each isolate.

part of "developer.dart";

@patch
class UserTag {
  @patch
  factory UserTag(String label) {
    return new _UserTag(label);
  }
  @patch
  static UserTag get defaultTag => _getDefaultTag();
}

@pragma("vm:entry-point")
final class _UserTag implements UserTag {
  // The VM counts the default tag and enforces 256 despite maxUserTags == 64.
  static const int _limit = 256;
  static final _UserTag _defaultTag = new _UserTag._('Default');
  static final Map<String, _UserTag> _tags = <String, _UserTag>{
    _defaultTag.label: _defaultTag,
  };
  static _UserTag? _currentTag;

  final String label;

  _UserTag._(this.label);

  factory _UserTag(String label) {
    final existing = _tags[label];
    if (existing != null) return existing;
    if (_tags.length >= _limit) {
      throw new UnsupportedError('UserTag instance limit ($_limit) reached.');
    }
    return _tags[label] = new _UserTag._(label);
  }

  UserTag makeCurrent() {
    final previous = _currentTag ?? _defaultTag;
    _currentTag = this;
    return previous;
  }
}

@patch
UserTag getCurrentTag() => _getCurrentTag();

UserTag _getCurrentTag() => _UserTag._currentTag ?? _UserTag._defaultTag;

UserTag _getDefaultTag() => _UserTag._defaultTag;
