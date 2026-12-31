// An enum with the name and the constants of one of the program.
enum Op { max, mul, sub, add }

String otherName(Object? x) => switch (x) { Op.add => 'other add', Op.max => 'other max', _ => '-' };
