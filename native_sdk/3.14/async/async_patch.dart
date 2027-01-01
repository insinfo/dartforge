// The controller of Dart 3.14, which schedules the body of an `async*` function in
// the zone of the subscription, over our `_AwaitState`.

@pragma("vm:entry-point")
class _AsyncStarStreamController<T> extends _AwaitState {
  StreamController<T> controller;
  void Function(Object?)? asyncStarBody;

  /// The zone that the body runs in: the one of the subscription.
  Zone zone = Zone.current;
  bool isAdding = false;
  bool onListenReceived = false;
  bool isScheduled = false;
  bool isSuspendedAtYield = false;
  _Future? cancellationFuture = null;

  Stream<T> get stream {
    return controller.stream;
  }

  void runBody() {
    isScheduled = false;
    isSuspendedAtYield = false;
    asyncStarBody!(!controller.hasListener);
  }

  void scheduleGenerator() {
    if (isScheduled || controller.isPaused || isAdding) {
      return;
    }
    isScheduled = true;
    zone.scheduleMicrotask(runBody);
  }

  // Adds the event to the stream. Returns true if the generator must end.
  bool add(T event) {
    if (!onListenReceived) throw StateError("yield before stream is listened to");
    if (isSuspendedAtYield) throw StateError("unexpected yield");
    controller.add(event);
    if (!controller.hasListener) {
      return true;
    }

    scheduleGenerator();
    isSuspendedAtYield = true;
    return false;
  }

  // Adds the elements of `stream`; the generator is scheduled again when all
  // of them are consumed. Returns true if the generator must end.
  bool addStream(Stream<T> stream) {
    if (!onListenReceived) throw StateError("yield before stream is listened to");
    if (!controller.hasListener) {
      return true;
    }

    isAdding = true;
    final whenDoneAdding = controller.addStream(stream, cancelOnError: false);
    final self = this;
    whenDoneAdding.then((_) {
      self.isAdding = false;
      self.scheduleGenerator();
      if (!self.isScheduled) self.isSuspendedAtYield = true;
    });

    return false;
  }

  void addError(Object error, StackTrace stackTrace) {
    final future = cancellationFuture;
    if ((future != null) && future._mayComplete) {
      future._completeError(error, stackTrace);
      return;
    }
    if (!controller.hasListener) return;
    controller.addError(error, stackTrace);
  }

  void close() {
    final future = cancellationFuture;
    if ((future != null) && future._mayComplete) {
      future._completeWithValue(null);
    }
    controller.close();
  }

  _AsyncStarStreamController() : controller = new StreamController(sync: true) {
    controller.onListen = this.onListen;
    controller.onResume = this.onResume;
    controller.onCancel = this.onCancel;
  }

  void onListen() {
    assert(!onListenReceived);
    onListenReceived = true;
    zone = Zone.current;
    scheduleGenerator();
  }

  void onResume() {
    if (isSuspendedAtYield) {
      scheduleGenerator();
    }
  }

  Future<void>? onCancel() {
    if (controller.isClosed) {
      return null;
    }
    if (cancellationFuture == null) {
      cancellationFuture = new _Future();
      // Only resumes a generator suspended in a `yield`; cancellation does not
      // affect a generator suspended in an `await`.
      if (isSuspendedAtYield) {
        scheduleGenerator();
      }
    }
    return cancellationFuture;
  }
}
