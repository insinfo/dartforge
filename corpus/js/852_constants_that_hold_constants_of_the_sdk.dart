// A constant that holds a constant of the SDK is equal to itself and different
// from another one: in an assertion, in `identical` and in the keys of a map.
import 'dart:convert';

enum Pace {
  none(Duration.zero),
  slow(Duration(seconds: 2)),
  fast(Duration(milliseconds: 5));

  final Duration length;
  const Pace(this.length);
}

class Move {
  final Pace pace;
  const Move(this.pace)
      : assert(pace == Pace.none || pace == Pace.slow, 'too fast');
  const Move.still(this.pace) : assert(identical(pace, Pace.none), 'moving');
}

class Holder {
  final Object? value;
  const Holder(this.value);
}

class Coded {
  final Holder codec;
  final String name;
  const Coded(this.codec)
      : assert(identical(codec, const Holder(utf8)), 'another codec'),
        name = identical(codec, const Holder(utf8)) ? 'text' : 'bytes';
}

const still = Move(Pace.none);
const slow = Move(Pace.slow);
const stopped = Move.still(Pace.none);
const coded = Coded(Holder(utf8));

const names = {
  Holder(utf8): 'utf8',
  Holder(latin1): 'latin1',
  Holder([Duration.zero]): 'zero',
  Pace.none: 'none',
  Pace.slow: 'slow',
};
const paces = {Pace.none, Pace.slow, Pace.fast};

const sameList = identical([Duration.zero], [Duration.zero]);
const samePace = Pace.none == Pace.none;
const otherPace = Pace.none == Pace.slow;
const choice = identical(Holder(utf8), Holder(utf8)) ? 'same' : 'other';
const wrong = identical(Holder(utf8), Holder(1)) ? 'same' : 'other';
const missing = double.infinity == null ? 'null' : 'a number';

int number(Pace pace) => switch (pace) {
      Pace.none => 0,
      Pace.slow => 1,
      Pace.fast => 2,
    };

void main() {
  print('${still.pace} ${slow.pace} ${stopped.pace} ${coded.name}');
  print(coded.codec.value == utf8);
  print(names.length);
  print(names[const Holder(utf8)]);
  print(names[const Holder(latin1)]);
  print(names[const Holder([Duration.zero])]);
  print('${names[Pace.none]} ${names[Pace.fast]}');
  print('${paces.length} ${paces.contains(Pace.slow)}');
  print('$sameList $samePace $otherPace');
  print('$choice $wrong $missing');
  print([for (final pace in Pace.values) number(pace)]);
}
