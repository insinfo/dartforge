// Read the trace clock before creating a stopwatch. A timed wait must advance
// both clocks, and the outer interval must cover the inner one in microseconds.
// Check shared generated task and flow IDs, explicit ID reuse, balanced tasks
// with recording disabled, and a distinct ID on another isolate.
import 'dart:developer';
import 'dart:isolate';

int child() => TimelineTask().pass();

Future<void> main() async {
  final first = Timeline.now;
  print(first > 0);
  final watch = Stopwatch()..start();
  await Future<void>.delayed(const Duration(milliseconds: 5));
  watch.stop();
  final elapsed = Timeline.now - first;
  print([elapsed > 0, watch.elapsedTicks > 0, elapsed >= watch.elapsedMicroseconds]);
  print(Timeline.now >= first + elapsed);
  final task = TimelineTask();
  task.start('work');
  task.finish();
  final id = task.pass();
  print([id != 0, TimelineTask.withTaskId(id).pass() == id]);
  print([Flow.begin(id: 123).id, Flow.begin().id == id + 1]);
  print(TimelineTask().pass() == id + 2);
  print(await Isolate.run(child) != id);
}
