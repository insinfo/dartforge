// Replaces a member of `_internal/vm/bin/io_service_patch.dart` of Dart 3.14: the
// VM's, except for the `sslProcessFilter` request, as in
// `../../io/io_service_patch.dart`.

// Copyright (c) 2013, the Dart project authors.  Please see the AUTHORS file
// for details. All rights reserved. Use of this source code is governed by a
// BSD-style license that can be found in the LICENSE file.

part of "common_patch.dart";

@patch
class _IOService {
  @patch
  static Future<Object?> _dispatch(int request, List data) {
    if (request == _IOService.sslProcessFilter) {
      return _SecureFilterImpl._processRequest(data);
    }
    int id;
    do {
      id = _getNextId();
    } while (_messageMap.containsKey(id));
    final Completer completer = Completer();
    try {
      if (_messageMap.isEmpty) {
        // This is the first outgoing request after being in an idle state,
        // make sure to mark [_receivePort] alive.
        _receivePort.keepIsolateAlive = true;
      }
      _messageMap[id] = completer;
      _port.send(<dynamic>[id, _receivePort.sendPort, request, data]);
    } catch (error) {
      _forwardResponse(id, error);
    }
    return completer.future;
  }
}
